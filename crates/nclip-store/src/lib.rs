//! `nclip-store` — 영속(T-16 · [DR-37](../../../docs/10-decision-record.md)). **DB 엔진을 링크하지 않는다.**
//!
//! ```text
//! data/store/
//! ├─ device.key            기기 로컬 비밀(keys 참조)
//! ├─ keys                  래핑된 마스터 키
//! ├─ index/seg-NNNNNN.idx  append-only 이벤트 로그(레코드마다 AEAD 봉투)
//! └─ blob/xy/<hex64>       내용 주소 blob(큰 표현 · blob_id = 키 있는 평문 해시)
//! ```
//!
//! 접근 패턴에 join도 트랜잭션 경합도 없다 — **쓰기는 끝에 붙이고, 재생으로 되살리고,
//! 살아 있는 것만 새 세그먼트로 압축한다**(로그가 잘하는 문제다 · [docs/06](../../../docs/06-storage-design.md)).
//!
//! | 원칙 | 구현 |
//! |---|---|
//! | 암호화 기본(DR-38) | 레코드·blob 전부 [`sealed`] 봉투 — 평문 폴백 없음 |
//! | 중복 제거(DR-37d) | `blob_id = SHA-256("nclip/blob-id-v1" ‖ master ‖ H(평문))` — 키 있는 파생이라 **확인 공격 오라클이 없다**(D-71 소멸 논리), 같은 평문 = 같은 파일 |
//! | 틀리면 교체(DR-37f) | [`HistoryStore`] 트레이트 — 셸은 파일 형식을 모른다 |
//! | 실패해도 앱은 산다(DR-31) | 저장 실패 = 로그 + `degraded` 플래그. 이력은 메모리에 살아 있다 |
#![forbid(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used))]

mod codec;
pub mod diag;
mod keys;
pub mod sealed;

use std::collections::HashMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use nclip_core::{ClipKind, RawRep};

const DOMAIN_IDX: &[u8] = b"idx-v1";
const DOMAIN_BLOB: &[u8] = b"blob-v1";
/// 이보다 큰 표현은 인덱스가 아니라 blob으로 — 인덱스는 작아야 재생이 싸다([docs/06 §2-1]).
const BLOB_MIN: usize = 16 * 1024;
/// 죽은 이벤트가 이 배율을 넘으면 열 때 압축한다.
const COMPACT_RATIO: usize = 3;

// ─────────────────────────────────────────────── 포트

/// 저장된 항목 — 이력 항목의 영속 형상(지문은 적재 때 재계산한다).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredItem {
    /// 항목 id — 셸이 부여하는 단조 증가 값(재시작 후에도 이어진다).
    pub id: u64,
    pub kind: ClipKind,
    pub label: String,
    pub reps: Vec<RawRep>,
    pub source_app: Option<String>,
    pub copies: u32,
    /// ★ 핀(T-18b0 기초) — 상한 제거에서 지켜진다. UI는 후속.
    pub pinned: bool,
    pub thumb: Option<(u32, u32, Vec<u8>)>,
    /// ★ 섬네일 PNG blob 참조(09-04 · EV_ADD3) — (id, 길이, 폭, 높이). 읽기·쓰기 공용.
    pub thumb_ref: Option<([u8; 32], u64, u32, u32)>,
    /// ★ 쓰기 전용: 새로 만든 섬네일 PNG(폭, 높이, 바이트) — `add`가 blob으로 쓰고 참조를 돌려준다.
    pub thumb_png: Option<(u32, u32, Vec<u8>)>,
    /// 생성 시각(epoch ms · T-13 기간 정책) — 구본(EV_ADD)은 0.
    pub created_ms: u64,
    /// ★ 미적재 blob 참조(09-03 지연 로드) — `(reps 인덱스, blob id, 평문 길이)`.
    /// 비어 있으면 전부 적재된 항목. 재기록(add)은 이 참조를 **그대로** 다시 쓴다
    /// — 핀/승격 재기록이 본문을 읽지 않아도 데이터가 안전하다.
    pub blobs: Vec<(u32, [u8; 32], u64)>,
}

fn blob_path_in(dir: &Path, id: &[u8; 32]) -> PathBuf {
    let hex: String = id.iter().map(|b| format!("{b:02x}")).collect();
    dir.join("blob").join(&hex[..2]).join(hex)
}

/// ★ blob 읽기 전용 손잡이(09-04 검색 색인) — **다른 스레드**에서 본문 blob을 복호한다(`Send` · 저장소 상태와 무관).
#[derive(Clone)]
pub struct BlobReader {
    dir: PathBuf,
    master: [u8; 32],
}

impl std::fmt::Debug for BlobReader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // 키는 찍지 않는다.
        f.debug_struct("BlobReader")
            .field("dir", &self.dir)
            .finish_non_exhaustive()
    }
}

impl BlobReader {
    /// 복호한 평문 — 없거나 손상이면 `None`.
    #[must_use]
    pub fn read(&self, id: &[u8; 32]) -> Option<Vec<u8>> {
        let bytes = std::fs::read(blob_path_in(&self.dir, id)).ok()?;
        sealed::open(DOMAIN_BLOB, &self.master, &bytes)
    }
}

/// `add`가 돌려주는 참조 — 셸이 항목에 붙여 두면 본문·섬네일을 내렸다 다시 읽을 수 있다(09-04 · 30 §3).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AddRefs {
    pub blobs: Vec<(u32, [u8; 32], u64)>,
    pub thumb: Option<([u8; 32], u64, u32, u32)>,
}

/// 이력 영속 포트(DR-37f) — 셸은 이것만 안다.
pub trait HistoryStore {
    /// 전체 재생 — 최신이 앞. 손상 레코드는 세고 버린다(fail-closed).
    fn load(&mut self) -> Vec<StoredItem>;
    /// 새 항목(또는 같은 id의 교체 — coalesce 완본). ★ 반환 = 이 기록이 가리키는 blob 참조(표현 인덱스 · id · 길이)
    /// — 셸이 항목에 붙여 두면 나중에 본문을 내리고 다시 읽을 수 있다(09-04 · 30 §3).
    fn add(&mut self, item: &StoredItem) -> AddRefs;
    /// 승격 — 맨 앞으로 + `copies` +1.
    fn touch(&mut self, id: u64);
    /// 제거(상한 축출 포함).
    fn remove(&mut self, id: u64);
    /// ★ 전부 지운다(`sec.clear_on_quit`) — 세그먼트·blob 실파일 삭제.
    fn wipe(&mut self);
    /// 저장이 한 번이라도 실패했는가(상태 표시용 — DR-31).
    fn degraded(&self) -> bool;
    /// ★ blob 하나 복호(09-03 지연 로드) — 접근 시 본문 채움. 없거나 손상이면 `None`.
    fn read_blob_by_id(&self, id: &[u8; 32]) -> Option<Vec<u8>>;
    /// ★ 지금 압축(09-04 · 30 §5) — 살아 있는 항목(최신이 앞)만 새 세그먼트로. 섬네일 이관 직후 인덱스를 줄인다.
    fn compact_now(&mut self, _live: &[StoredItem]) {}
    /// ★ 스레드용 blob 읽기 손잡이(09-04 검색 색인) — 파일 저장소만 준다.
    fn blob_reader(&self) -> Option<BlobReader> {
        None
    }
}

/// 저장 없이 도는 자리(열기 실패·테스트) — 전부 no-op.
#[derive(Debug)]
pub struct NullStore;

impl HistoryStore for NullStore {
    fn load(&mut self) -> Vec<StoredItem> {
        Vec::new()
    }
    fn add(&mut self, _: &StoredItem) -> AddRefs {
        AddRefs::default()
    }
    fn touch(&mut self, _: u64) {}
    fn remove(&mut self, _: u64) {}
    fn wipe(&mut self) {}
    fn degraded(&self) -> bool {
        false
    }
    fn read_blob_by_id(&self, _: &[u8; 32]) -> Option<Vec<u8>> {
        None
    }
}

// ─────────────────────────────────────────────── 파일 구현

/// [`FileStore::open`] 결과 — 셸이 콘솔·상태에 알릴 사실.
#[derive(Debug)]
pub struct OpenReport {
    pub store: FileStore,
    /// ★ 기기 키 불일치로 기존 기록을 `.locked`로 보관하고 새로 시작했다.
    pub archived: bool,
}

pub struct FileStore {
    dir: PathBuf,
    master: [u8; 32],
    /// 현재 세그먼트 번호(파일명 `seg-{n:06}.idx`).
    seg_no: u32,
    /// 재생으로 센 이벤트 수(압축 판단).
    events: usize,
    /// 재생 때 읽은 인덱스 바이트(압축 판단 — 09-04: 죽은 레코드가 크면(구본 RGBA 섬네일) 개수 조건 전에 줄인다).
    index_bytes: u64,
    /// blob 참조 수 — 0이 되면 실파일을 지운다.
    blob_refs: HashMap<[u8; 32], u32>,
    /// 항목 → 참조 blob 목록(제거 때 감산용).
    item_blobs: HashMap<u64, Vec<[u8; 32]>>,
    degraded: bool,
    /// 쓰기 실패 누계 — 압축이 새 세그먼트를 끝까지 썼는지 가리는 데 쓴다(12-25).
    write_errs: u64,
    /// 재생 때 찢긴·안 열리는 레코드가 나온 세그먼트(12-25) — 그 뒤에 이어 쓰지 않고, 압축 뒤 `.bad`로 보관한다.
    torn: Vec<PathBuf>,
}

// ★ 수동 Debug — 마스터 키는 어떤 로그에도 안 나간다.
impl std::fmt::Debug for FileStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FileStore")
            .field("dir", &self.dir)
            .field("seg_no", &self.seg_no)
            .field("events", &self.events)
            .field("degraded", &self.degraded)
            .finish_non_exhaustive()
    }
}

impl FileStore {
    /// `dir`(예: `data/store`)에서 연다. 폴더·키가 없으면 만든다.
    ///
    /// # Errors
    /// 폴더 생성·키 생성 실패(디스크가 아예 안 되는 자리) — 호출측은 [`NullStore`]로 강등한다.
    pub fn open(dir: &Path) -> std::io::Result<OpenReport> {
        std::fs::create_dir_all(dir.join("index"))?;
        std::fs::create_dir_all(dir.join("blob"))?;
        let (master, archived) = match keys::load_master(dir)? {
            keys::MasterLoad::Ready(m) => (m, false),
            keys::MasterLoad::Mismatch => {
                // ★ 보관은 삭제가 아니다 — index·blob·keys를 .locked로 옮기고 새로 시작.
                for name in ["index", "blob", "keys"] {
                    let p = dir.join(name);
                    if p.exists() {
                        if let Some(arch) = keys::archive_name(&p) {
                            let _ = std::fs::rename(&p, &arch);
                        }
                    }
                }
                std::fs::create_dir_all(dir.join("index"))?;
                std::fs::create_dir_all(dir.join("blob"))?;
                let keys::MasterLoad::Ready(m) = keys::load_master(dir)? else {
                    return Err(std::io::Error::other("키 재생성 실패"));
                };
                (m, true)
            }
        };
        let seg_no = last_seg_no(&dir.join("index")).unwrap_or(0).max(1);
        Ok(OpenReport {
            store: Self {
                dir: dir.to_path_buf(),
                master,
                seg_no,
                events: 0,
                index_bytes: 0,
                blob_refs: HashMap::new(),
                item_blobs: HashMap::new(),
                degraded: false,
                write_errs: 0,
                torn: Vec::new(),
            },
            archived,
        })
    }

    fn seg_path(&self, n: u32) -> PathBuf {
        self.dir.join("index").join(format!("seg-{n:06}.idx"))
    }

    fn blob_path(&self, id: &[u8; 32]) -> PathBuf {
        blob_path_in(&self.dir, id)
    }

    /// ★ 키 있는 내용 주소(DR-37d) — 평문 해시를 마스터로 감싼다(확인 공격 오라클 차단).
    fn blob_id(&self, plain: &[u8]) -> [u8; 32] {
        use sha2::{Digest, Sha256};
        let inner: [u8; 32] = Sha256::digest(plain).into();
        let mut h = Sha256::new();
        h.update(b"nclip/blob-id-v1");
        h.update(self.master);
        h.update(inner);
        h.finalize().into()
    }

    fn fail(&mut self, what: &str, e: &dyn std::fmt::Display) {
        // 같은 오류를 도배하지 않는다 — 첫 실패만 찍고 플래그를 세운다(DR-31).
        if !self.degraded {
            eprintln!("저장 실패({what}): {e} — 이력은 이 세션 동안 메모리에 유지됩니다");
        }
        self.degraded = true;
        self.write_errs += 1;
    }

    fn append_record(&mut self, plain: &[u8]) {
        let rec = match sealed::seal(DOMAIN_IDX, &self.master, plain) {
            Ok(s) => s,
            Err(e) => return self.fail("봉인", &e),
        };
        let Ok(len) = u32::try_from(rec.len()) else {
            return self.fail("쓰기", &"레코드가 4GB를 넘는다");
        };
        // ★ 길이와 본문을 한 덩어리로 쓴다(12-25) — 둘 사이에서 실패하면 길이만 남은 반쪽 레코드가 된다.
        let mut buf = Vec::with_capacity(4 + rec.len());
        buf.extend_from_slice(&len.to_le_bytes());
        buf.extend_from_slice(&rec);
        let path = self.seg_path(self.seg_no);
        match append_whole(&path, &buf) {
            Ok(()) => self.events += 1,
            Err((e, rolled_back)) => {
                // ★ 반쪽을 되돌리지 못했으면 이 세그먼트 뒤에 더 붙이지 않는다 — 찢긴 자리 뒤의 기록은
                //   재생 때 경계를 잃는다(12-14 디스크 가득 → 12-25 재기동 때 이력이 12-14로 되돌아간 사고).
                if !rolled_back {
                    self.seg_no += 1;
                }
                self.fail("쓰기", &e);
            }
        }
    }

    fn write_blob(&mut self, plain: &[u8]) -> Option<[u8; 32]> {
        let id = self.blob_id(plain);
        let path = self.blob_path(&id);
        if !path.exists() {
            let parent = path.parent()?;
            let rec = match sealed::seal(DOMAIN_BLOB, &self.master, plain) {
                Ok(s) => s,
                Err(e) => {
                    self.fail("blob 봉인", &e);
                    return None;
                }
            };
            if let Err(e) =
                std::fs::create_dir_all(parent).and_then(|()| std::fs::write(&path, &rec))
            {
                self.fail("blob 쓰기", &e);
                return None;
            }
        }
        Some(id)
    }

    fn read_blob(&self, id: &[u8; 32]) -> Option<Vec<u8>> {
        let bytes = std::fs::read(self.blob_path(id)).ok()?;
        sealed::open(DOMAIN_BLOB, &self.master, &bytes)
    }

    /// Add 레코드 본문 인코딩 — blob 참조 수·항목→blob 표를 갱신한다. 반환 = (레코드, blob 참조 목록).
    fn encode_add(&mut self, item: &StoredItem) -> (Vec<u8>, AddRefs) {
        let mut w = codec::W::new();
        w.u8(EV_ADD3);
        w.u64(item.created_ms);
        w.u64(item.id);
        w.u8(kind_code(item.kind));
        w.u32(item.copies);
        w.u8(u8::from(item.pinned));
        w.opt_str(item.source_app.as_deref());
        w.str(&item.label);
        let mut ids = Vec::new();
        let mut refs = Vec::new();
        // ★ 섬네일(09-04 · 30 §5 A): 참조가 있으면 참조 · 새 PNG면 blob으로 쓰고 참조 · (구본) RGBA는 인라인.
        let mut thumb_ref = item.thumb_ref;
        if thumb_ref.is_none() {
            if let Some((tw, th, png)) = &item.thumb_png {
                if let Some(id) = self.write_blob(png) {
                    thumb_ref = Some((id, png.len() as u64, *tw, *th));
                }
            }
        }
        if let Some((id, len, tw, th)) = thumb_ref {
            w.u8(2);
            w.0.extend_from_slice(&id);
            w.u64(len);
            w.u32(tw);
            w.u32(th);
            ids.push(id);
        } else if let Some((tw, th, rgba)) = &item.thumb {
            w.u8(1);
            w.u32(*tw);
            w.u32(*th);
            w.bytes(rgba);
        } else {
            w.u8(0);
        }
        w.u32(u32::try_from(item.reps.len()).unwrap_or(0));
        for (ri, r) in item.reps.iter().enumerate() {
            w.str(&r.format);
            // ★ 미적재 참조(지연 로드) — blob은 이미 실재: 참조만 다시 쓴다(09-03).
            if let Some(&(_, bid, len)) = item.blobs.iter().find(|(bi, _, _)| *bi as usize == ri) {
                w.u8(1);
                w.0.extend_from_slice(&bid);
                w.u64(len);
                ids.push(bid);
                refs.push((ri as u32, bid, len));
                continue;
            }
            if r.data.len() >= BLOB_MIN {
                if let Some(id) = self.write_blob(&r.data) {
                    w.u8(1);
                    w.0.extend_from_slice(&id);
                    w.u64(r.data.len() as u64);
                    ids.push(id);
                    refs.push((ri as u32, id, r.data.len() as u64));
                    continue;
                }
                // blob 실패 — 인라인 폴백(레코드가 커지지만 데이터는 산다).
            }
            w.u8(0);
            w.bytes(&r.data);
        }
        for id in &ids {
            *self.blob_refs.entry(*id).or_insert(0) += 1;
        }
        self.item_blobs.insert(item.id, ids);
        (
            w.0,
            AddRefs {
                blobs: refs,
                thumb: thumb_ref,
            },
        )
    }

    /// `with_time` = EV_ADD2(생성 시각 포함) · EV_ADD 구본은 0으로 복원(기간 면제).
    fn decode_add(&self, body: &[u8], with_time: bool) -> Option<(StoredItem, Vec<[u8; 32]>)> {
        let mut r = codec::R(body);
        let created_ms = if with_time { r.u64()? } else { 0 };
        let id = r.u64()?;
        let kind = kind_from(r.u8()?)?;
        let copies = r.u32()?;
        let pinned = r.u8()? == 1;
        let source_app = r.opt_str()?;
        let label = r.str()?;
        let mut ids = Vec::new();
        let mut thumb = None;
        let mut thumb_ref = None;
        match r.u8()? {
            1 => thumb = Some((r.u32()?, r.u32()?, r.bytes()?.to_vec())),
            // ★ EV_ADD3 — PNG blob 참조(09-04). 참조 수에 센다(항목 삭제 때 같이 지워진다).
            2 => {
                let (idb, rest) = r.0.split_at_checked(32)?;
                r.0 = rest;
                let mut bid = [0u8; 32];
                bid.copy_from_slice(idb);
                let len = r.u64()?;
                let (tw, th) = (r.u32()?, r.u32()?);
                ids.push(bid);
                thumb_ref = Some((bid, len, tw, th));
            }
            _ => {}
        }
        let n = r.u32()? as usize;
        let mut reps = Vec::with_capacity(n.min(1024));
        let mut blobs = Vec::new();
        for ri in 0..n {
            let format = r.str()?;
            let data = match r.u8()? {
                1 => {
                    let (idb, rest) = r.0.split_at_checked(32)?;
                    r.0 = rest;
                    let mut bid = [0u8; 32];
                    bid.copy_from_slice(idb);
                    let len = r.u64()?;
                    // ★ 지연 로드(09-03) — 여기서 복호하지 않는다: 참조만 수집.
                    //   (기동 = 인덱스 14.5MB만 · 본문 254MB는 접근 시 · 실측 근거)
                    ids.push(bid);
                    #[allow(clippy::cast_possible_truncation)]
                    blobs.push((ri as u32, bid, len));
                    Vec::new()
                }
                _ => r.bytes()?.to_vec(),
            };
            reps.push(RawRep { format, data });
        }
        Some((
            StoredItem {
                id,
                kind,
                label,
                reps,
                source_app,
                copies,
                pinned,
                thumb,
                thumb_ref,
                thumb_png: None,
                blobs,
                created_ms,
            },
            ids,
        ))
    }

    /// 세그먼트 전체 재생 — (살아 있는 항목: 최신 앞) + 이벤트 수.
    fn replay(&mut self) -> (Vec<StoredItem>, usize) {
        let mut items: Vec<StoredItem> = Vec::new();
        let mut events = 0usize;
        let mut dropped = 0usize;
        let dir = self.dir.join("index");
        let mut segs: Vec<PathBuf> = std::fs::read_dir(&dir)
            .map(|rd| {
                rd.filter_map(Result::ok)
                    .map(|e| e.path())
                    .filter(|p| p.extension().is_some_and(|x| x == "idx"))
                    .collect()
            })
            .unwrap_or_default();
        segs.sort();
        for seg in segs {
            let Ok(bytes) = std::fs::read(&seg) else {
                continue;
            };
            self.index_bytes += bytes.len() as u64;
            let mut off = 0usize;
            let mut bad = false;
            while off + 4 <= bytes.len() {
                let Some((plain, next)) = record_at(&bytes, off, &self.master) else {
                    // ★ 찢긴·안 열리는 레코드(12-25) — 그 레코드만 버리고, 뒤에서 **열리는** 다음 레코드를 찾아 잇는다.
                    //   봉투(AEAD)가 열려야만 레코드로 치므로 손상·바꿔치기를 받아들이는 일은 없다(fail-closed 유지).
                    //   종전에는 여기서 세그먼트의 나머지를 전부 버려, 중간 한 건이 깨지면 그 뒤 기록이 다 사라졌다.
                    dropped += 1;
                    bad = true;
                    match (off + 1..bytes.len())
                        .find(|&o| record_at(&bytes, o, &self.master).is_some())
                    {
                        Some(o) => {
                            off = o;
                            continue;
                        }
                        None => break,
                    }
                };
                off = next;
                events += 1;
                let mut r = codec::R(&plain);
                match r.u8() {
                    Some(tag @ (EV_ADD | EV_ADD2 | EV_ADD3)) => {
                        if let Some((item, ids)) = self.decode_add(&plain[1..], tag != EV_ADD) {
                            for id in &ids {
                                *self.blob_refs.entry(*id).or_insert(0) += 1;
                            }
                            if let Some(old) = items.iter().position(|it| it.id == item.id) {
                                let old_id = items[old].id;
                                items.remove(old);
                                self.deref_blobs_of(old_id);
                            }
                            self.item_blobs.insert(item.id, ids);
                            items.insert(0, item);
                        } else {
                            dropped += 1;
                        }
                    }
                    Some(EV_TOUCH) => {
                        if let Some(id) = r.u64() {
                            if let Some(i) = items.iter().position(|it| it.id == id) {
                                let mut it = items.remove(i);
                                it.copies += 1;
                                items.insert(0, it);
                            }
                        }
                    }
                    Some(EV_REMOVE) => {
                        if let Some(id) = r.u64() {
                            if let Some(i) = items.iter().position(|it| it.id == id) {
                                items.remove(i);
                                self.deref_blobs_of(id);
                            }
                        }
                    }
                    _ => dropped += 1,
                }
            }
            // 4바이트가 안 되는 꼬리(길이만 반쯤 써진 것)도 찢긴 것이다.
            if bad || off != bytes.len() {
                self.torn.push(seg);
            }
        }
        if dropped > 0 {
            eprintln!("저장소: 손상 레코드 {dropped}건 건너뜀(fail-closed)");
        }
        (items, events)
    }

    fn deref_blobs_of(&mut self, item_id: u64) {
        for id in self.item_blobs.remove(&item_id).unwrap_or_default() {
            if let Some(n) = self.blob_refs.get_mut(&id) {
                *n = n.saturating_sub(1);
                if *n == 0 {
                    self.blob_refs.remove(&id);
                    let _ = std::fs::remove_file(self.blob_path(&id));
                }
            }
        }
    }

    /// 살아 있는 항목만 새 세그먼트로 다시 쓰고 옛 세그먼트를 지운다.
    ///
    /// ★ 12-25: 새 세그먼트를 **끝까지 썼을 때만** 옛것을 지운다(쓰다 실패하면 옛것이 유일한 사본이다 —
    ///   남겨 두면 재생이 옛것 → 새것 순으로 읽어 같은 결과가 된다). 찢긴 세그먼트는 지우지 않고 `.bad`로 보관한다.
    fn compact(&mut self, items: &[StoredItem]) {
        let old: Vec<PathBuf> = (0..=self.seg_no).map(|n| self.seg_path(n)).collect();
        let torn = std::mem::take(&mut self.torn);
        let errs = self.write_errs;
        self.seg_no += 1;
        self.events = 0;
        // 최신이 앞인 목록을 **오래된 것부터** Add — 재생하면 같은 순서가 된다.
        for it in items.iter().rev() {
            let (plain, _) = self.encode_add(it);
            self.append_record(&plain);
            // 참조 수는 재생 때 이미 셌다 — encode_add의 재가산을 상쇄한다.
            for id in self.item_blobs.get(&it.id).cloned().unwrap_or_default() {
                if let Some(n) = self.blob_refs.get_mut(&id) {
                    *n = n.saturating_sub(1);
                }
            }
        }
        if self.write_errs != errs {
            return;
        }
        // ★ 새 세그먼트가 **디스크에 닿은 뒤에만** 옛것을 지운다(12-25 · T-105) — 쓰기가 성공해도 아직 OS 캐시에만
        //   있을 수 있고, 그 상태에서 옛것을 지운 직후 전원이 나가면 둘 다 없다. 항목이 없어 새 파일이 안 생긴
        //   경우(빈 이력)는 지울 것만 지운다. 레코드마다의 동기화는 하지 않는다 — 캡처마다 UI 스레드에서 디스크를
        //   기다리게 되고, 찢긴 꼬리는 재생이 그 한 건만 버리므로 잃는 것은 마지막 몇 건뿐이다.
        let new_seg = self.seg_path(self.seg_no);
        if new_seg.exists() {
            // 읽기 전용 핸들로는 Windows에서 동기화가 거부된다 — 쓰기 핸들로 연다.
            let synced = std::fs::OpenOptions::new()
                .append(true)
                .open(&new_seg)
                .and_then(|f| f.sync_all());
            if let Err(e) = synced {
                self.fail("동기화", &e);
                return;
            }
        }
        for p in old {
            if torn.contains(&p) {
                let _ = std::fs::rename(&p, p.with_extension("bad"));
            } else {
                let _ = std::fs::remove_file(p);
            }
        }
    }
}

/// `off`에서 시작하는 레코드 하나 — (평문, 다음 레코드 자리). 길이가 파일을 넘거나 봉투가 안 열리면 `None`.
fn record_at(bytes: &[u8], off: usize, master: &[u8; 32]) -> Option<(Vec<u8>, usize)> {
    let len = u32::from_le_bytes(bytes.get(off..off + 4)?.try_into().ok()?) as usize;
    let end = (off + 4).checked_add(len)?;
    let rec = bytes.get(off + 4..end)?;
    // 싼 검사 먼저 — 다음 레코드를 찾느라 바이트마다 불릴 때 복호를 시도하지 않게.
    if !sealed::is_sealed(rec) {
        return None;
    }
    Some((sealed::open(DOMAIN_IDX, master, rec)?, end))
}

/// 세그먼트 끝에 레코드 한 덩어리를 붙인다. 실패하면 (오류, 원래 길이로 되돌렸는가).
fn append_whole(path: &Path, buf: &[u8]) -> Result<(), (std::io::Error, bool)> {
    let before = std::fs::metadata(path).map_or(0, |m| m.len());
    let r = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut f| f.write_all(buf));
    let Err(e) = r else { return Ok(()) };
    // 붙이기 전용 핸들로는 Windows에서 길이를 못 줄인다 — 쓰기 핸들로 다시 연다.
    let rolled_back = match std::fs::metadata(path) {
        Ok(m) if m.len() == before => true,
        Ok(_) => std::fs::OpenOptions::new()
            .write(true)
            .open(path)
            .and_then(|f| f.set_len(before))
            .is_ok(),
        // 파일이 아예 안 생겼다 = 찢긴 것이 없다.
        Err(_) => before == 0,
    };
    Err((e, rolled_back))
}

const EV_ADD: u8 = 1;
const EV_TOUCH: u8 = 2;
const EV_REMOVE: u8 = 3;
/// ★ 생성 시각이 붙은 Add(T-13 · 09-01) — 구본 EV_ADD도 계속 읽는다(마이그레이션 불요).
const EV_ADD2: u8 = 4;
/// ★ 섬네일 = PNG blob 참조(09-04 · 30 §5 A) — 몸통은 EV_ADD2와 같고 섬네일 태그 2가 추가. 구본 둘 다 계속 읽는다.
const EV_ADD3: u8 = 5;

fn kind_code(k: ClipKind) -> u8 {
    match k {
        ClipKind::Text => 0,
        ClipKind::RichText => 1,
        ClipKind::Image => 2,
        ClipKind::Object => 3,
        ClipKind::Files => 4,
        ClipKind::Color => 5,
    }
}

fn kind_from(c: u8) -> Option<ClipKind> {
    Some(match c {
        0 => ClipKind::Text,
        1 => ClipKind::RichText,
        2 => ClipKind::Image,
        3 => ClipKind::Object,
        4 => ClipKind::Files,
        5 => ClipKind::Color,
        _ => return None,
    })
}

fn last_seg_no(index_dir: &Path) -> Option<u32> {
    std::fs::read_dir(index_dir)
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|e| {
            e.path()
                .file_stem()?
                .to_str()?
                .strip_prefix("seg-")?
                .parse::<u32>()
                .ok()
        })
        .max()
}

impl HistoryStore for FileStore {
    fn load(&mut self) -> Vec<StoredItem> {
        self.index_bytes = 0;
        let (items, events) = self.replay();
        self.events = events;
        // 죽은 이벤트가 살아 있는 항목의 몇 배면 열 때 한 번 압축한다. ★ 09-04: 인덱스가 8MB를 넘고 죽은 이벤트가
        //   하나라도 있으면 개수와 무관하게 압축 — 구본 RGBA 섬네일 레코드(장당 1MB)가 개수 조건을 못 채운 채 남는다.
        let big_dead = self.index_bytes > 8 << 20 && events > items.len();
        // ★ 12-25: 찢긴 세그먼트가 있으면 조건과 무관하게 깨끗한 새 세그먼트로 옮긴다 — 찢긴 꼬리 뒤에 이어 쓰면
        //   새 기록이 다음 재생 때 경계를 잃는다. 압축이 실패해도 seg_no는 새 세그먼트를 가리킨다.
        if events > items.len() * COMPACT_RATIO + 64 || big_dead || !self.torn.is_empty() {
            self.compact(&items);
        }
        items
    }

    fn add(&mut self, item: &StoredItem) -> AddRefs {
        let (plain, refs) = self.encode_add(item);
        self.append_record(&plain);
        refs
    }

    fn touch(&mut self, id: u64) {
        let mut w = codec::W::new();
        w.u8(EV_TOUCH);
        w.u64(id);
        self.append_record(&w.0);
    }

    fn remove(&mut self, id: u64) {
        let mut w = codec::W::new();
        w.u8(EV_REMOVE);
        w.u64(id);
        self.append_record(&w.0);
        self.deref_blobs_of(id);
    }

    fn wipe(&mut self) {
        let _ = std::fs::remove_dir_all(self.dir.join("index"));
        let _ = std::fs::remove_dir_all(self.dir.join("blob"));
        let _ = std::fs::create_dir_all(self.dir.join("index"));
        let _ = std::fs::create_dir_all(self.dir.join("blob"));
        self.blob_refs.clear();
        self.item_blobs.clear();
        self.events = 0;
        self.seg_no += 1;
    }

    fn degraded(&self) -> bool {
        self.degraded
    }

    fn read_blob_by_id(&self, id: &[u8; 32]) -> Option<Vec<u8>> {
        self.read_blob(id)
    }

    fn compact_now(&mut self, live: &[StoredItem]) {
        self.compact(live);
    }

    fn blob_reader(&self) -> Option<BlobReader> {
        Some(BlobReader {
            dir: self.dir.clone(),
            master: self.master,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("nclip-store-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn item(id: u64, label: &str, data: &[u8]) -> StoredItem {
        StoredItem {
            id,
            kind: ClipKind::Text,
            label: label.into(),
            reps: vec![RawRep {
                format: "CF_UNICODETEXT".into(),
                data: data.to_vec(),
            }],
            source_app: Some("test".into()),
            copies: 1,
            pinned: false,
            thumb: None,
            thumb_ref: None,
            thumb_png: None,
            created_ms: 1_700_000_000_000,
            blobs: Vec::new(),
        }
    }

    /// ★ 넣은 것이 다시 열면 그대로 온다 — 이 크레이트의 존재 이유.
    #[test]
    fn add_survives_reopen_newest_first() {
        let d = tmp("roundtrip");
        {
            let mut s = FileStore::open(&d).unwrap().store;
            s.add(&item(1, "하나", b"one"));
            s.add(&item(2, "둘", b"two"));
        }
        let mut s = FileStore::open(&d).unwrap().store;
        let items = s.load();
        assert_eq!(
            items.iter().map(|i| i.id).collect::<Vec<_>>(),
            vec![2, 1],
            "최신이 앞"
        );
        assert_eq!(items[0].label, "둘");
        assert_eq!(items[1].reps[0].data, b"one");
        assert!(!s.degraded());
        let _ = std::fs::remove_dir_all(d);
    }

    /// 승격·제거가 재생에 반영된다.
    #[test]
    fn touch_reorders_and_remove_deletes() {
        let d = tmp("events");
        {
            let mut s = FileStore::open(&d).unwrap().store;
            s.add(&item(1, "a", b"a"));
            s.add(&item(2, "b", b"b"));
            s.add(&item(3, "c", b"c"));
            s.touch(1); // a를 맨 위로
            s.remove(2); // b 삭제
        }
        let mut s = FileStore::open(&d).unwrap().store;
        let items = s.load();
        assert_eq!(items.iter().map(|i| i.id).collect::<Vec<_>>(), vec![1, 3]);
        assert_eq!(items[0].copies, 2, "승격 = copies +1");
        let _ = std::fs::remove_dir_all(d);
    }

    /// ★ 큰 표현은 blob으로 가고, 같은 평문은 **한 파일**이다(중복 제거 — DR-37d).
    #[test]
    fn big_reps_dedup_into_one_blob() {
        let d = tmp("blob");
        let big = vec![7u8; BLOB_MIN + 1];
        {
            let mut s = FileStore::open(&d).unwrap().store;
            s.add(&item(1, "x", &big));
            s.add(&item(2, "y", &big));
        }
        let count = walk_files(&d.join("blob"));
        assert_eq!(count, 1, "같은 평문 = 같은 blob_id = 한 파일");
        let mut s = FileStore::open(&d).unwrap().store;
        let items = s.load();
        // ★ 지연 로드(09-03) — 기동은 참조만, 본문은 접근 시 복호.
        assert!(items[0].reps[0].data.is_empty(), "기동 때 본문 미적재");
        let (ri, bid, len) = items[0].blobs[0];
        assert_eq!(ri, 0);
        let plain = s.read_blob_by_id(&bid).expect("접근 시 복호");
        assert_eq!(plain.len() as u64, len);
        assert_eq!(plain, big, "blob이 되살아난다(지연)");
        // 한 항목을 지워도 파일은 남고(공유), 둘 다 지우면 사라진다.
        s.remove(1);
        assert_eq!(walk_files(&d.join("blob")), 1);
        s.remove(2);
        assert_eq!(walk_files(&d.join("blob")), 0, "참조 0 = 실파일 삭제");
        let _ = std::fs::remove_dir_all(d);
    }

    /// 디스크의 blob·레코드는 평문이 아니다(DR-38 — 암호화 기본).
    #[test]
    fn nothing_on_disk_is_plaintext() {
        let d = tmp("sealed");
        let big = vec![0x41u8; BLOB_MIN + 100]; // "AAAA…"
        {
            let mut s = FileStore::open(&d).unwrap().store;
            s.add(&item(1, "비밀텍스트", &big));
        }
        for f in all_files(&d) {
            let bytes = std::fs::read(&f).unwrap();
            let looks_plain = bytes
                .windows(8)
                .any(|w| w == b"AAAAAAAA" || w == "비밀".as_bytes());
            assert!(!looks_plain, "{} 에 평문이 보인다", f.display());
        }
        let _ = std::fs::remove_dir_all(d);
    }

    /// 잘린 꼬리(크래시)는 그 앞까지 살린다 — 전체를 버리지 않는다.
    #[test]
    fn truncated_tail_keeps_earlier_records() {
        let d = tmp("trunc");
        {
            let mut s = FileStore::open(&d).unwrap().store;
            s.add(&item(1, "a", b"a"));
            s.add(&item(2, "b", b"b"));
        }
        // 세그먼트 꼬리를 몇 바이트 자른다(마지막 레코드 파괴).
        let seg = d.join("index").join("seg-000001.idx");
        let bytes = std::fs::read(&seg).unwrap();
        std::fs::write(&seg, &bytes[..bytes.len() - 3]).unwrap();
        let mut s = FileStore::open(&d).unwrap().store;
        let items = s.load();
        assert_eq!(items.iter().map(|i| i.id).collect::<Vec<_>>(), vec![1]);
        let _ = std::fs::remove_dir_all(d);
    }

    /// 세그먼트 파일의 레코드 경계(시작 오프셋 목록 + 끝).
    fn bounds(bytes: &[u8]) -> Vec<usize> {
        let mut v = vec![0usize];
        let mut off = 0usize;
        while off + 4 <= bytes.len() {
            off += 4 + u32::from_le_bytes(bytes[off..off + 4].try_into().unwrap()) as usize;
            v.push(off);
        }
        v
    }

    fn ids(s: &mut FileStore) -> Vec<u64> {
        s.load().iter().map(|i| i.id).collect()
    }

    /// ★ 12-25 재현: 중간 레코드 하나가 깨져도 **그 뒤 기록은 산다**(종전 = 뒤가 전부 사라져 이력이 옛 상태로 되돌아감).
    #[test]
    fn broken_middle_record_keeps_later_records() {
        let d = tmp("mid");
        {
            let mut s = FileStore::open(&d).unwrap().store;
            s.add(&item(1, "a", b"a"));
            s.add(&item(2, "b", b"b"));
            let mut pin = item(3, "c", b"c");
            pin.pinned = true;
            s.add(&pin);
            s.remove(1);
        }
        let seg = d.join("index").join("seg-000001.idx");
        let mut bytes = std::fs::read(&seg).unwrap();
        let b = bounds(&bytes);
        bytes[b[2] - 1] ^= 0xff; // 2번 레코드의 인증 태그를 깬다
        std::fs::write(&seg, &bytes).unwrap();
        let mut s = FileStore::open(&d).unwrap().store;
        let items = s.load();
        assert_eq!(items.iter().map(|i| i.id).collect::<Vec<_>>(), vec![3]);
        assert!(items[0].pinned, "깨진 레코드 뒤의 고정 항목이 산다");
        assert!(
            d.join("index").join("seg-000001.bad").exists(),
            "찢긴 원본은 보관"
        );
        // 깨끗한 새 세그먼트로 옮겨졌다 — 다시 열어도 같고, 새 기록도 남는다.
        s.add(&item(4, "d", b"d"));
        let mut s2 = FileStore::open(&d).unwrap().store;
        assert_eq!(ids(&mut s2), vec![4, 3]);
        let _ = std::fs::remove_dir_all(d);
    }

    /// ★ 반쪽만 써진 레코드(디스크 가득 · 강제 종료) 뒤에 이어 쓴 기록도 산다.
    #[test]
    fn half_written_record_does_not_swallow_what_follows() {
        let d = tmp("half");
        {
            let mut s = FileStore::open(&d).unwrap().store;
            s.add(&item(1, "a", b"a"));
            s.add(&item(2, "b", b"b"));
        }
        let seg = d.join("index").join("seg-000001.idx");
        let bytes = std::fs::read(&seg).unwrap();
        let b = bounds(&bytes);
        // 1번 · (1번의 앞 절반 = 반쪽 레코드) · 2번
        let mut torn = bytes[..b[1]].to_vec();
        torn.extend_from_slice(&bytes[..b[1] / 2]);
        torn.extend_from_slice(&bytes[b[1]..]);
        std::fs::write(&seg, &torn).unwrap();
        let mut s = FileStore::open(&d).unwrap().store;
        assert_eq!(ids(&mut s), vec![2, 1]);
        let _ = std::fs::remove_dir_all(d);
    }

    /// ★ 잘린 꼬리 뒤에 새 기록을 붙여도 다음에 열 때 남는다(종전 = 잘린 꼬리에 이어 써서 새 기록이 같이 버려짐).
    #[test]
    fn records_added_after_a_torn_tail_survive() {
        let d = tmp("tail");
        {
            let mut s = FileStore::open(&d).unwrap().store;
            s.add(&item(1, "a", b"a"));
            s.add(&item(2, "b", b"b"));
        }
        let seg = d.join("index").join("seg-000001.idx");
        let bytes = std::fs::read(&seg).unwrap();
        std::fs::write(&seg, &bytes[..bytes.len() - 3]).unwrap();
        {
            let mut s = FileStore::open(&d).unwrap().store;
            assert_eq!(ids(&mut s), vec![1]);
            s.add(&item(3, "c", b"c"));
        }
        let mut s = FileStore::open(&d).unwrap().store;
        assert_eq!(ids(&mut s), vec![3, 1]);
        let _ = std::fs::remove_dir_all(d);
    }

    /// ★ 기기 키가 바뀌면 기존 기록은 `.locked` 보관 + 빈 상태로 새 출발(fail-closed).
    #[test]
    fn device_key_change_archives_and_starts_fresh() {
        let d = tmp("lock");
        {
            let mut s = FileStore::open(&d).unwrap().store;
            s.add(&item(1, "a", b"a"));
        }
        std::fs::write(d.join("device.key"), [9u8; 32]).unwrap();
        let rep = FileStore::open(&d).unwrap();
        assert!(rep.archived, "보관 사실을 알린다");
        let mut s = rep.store;
        assert!(s.load().is_empty(), "새 출발");
        assert!(d.join("index.locked").exists(), "보관은 삭제가 아니다");
        let _ = std::fs::remove_dir_all(d);
    }

    /// wipe는 실파일까지 지운다(`sec.clear_on_quit`).
    #[test]
    fn wipe_deletes_files() {
        let d = tmp("wipe");
        let mut s = FileStore::open(&d).unwrap().store;
        s.add(&item(1, "a", &vec![1u8; BLOB_MIN + 1]));
        s.wipe();
        assert_eq!(walk_files(&d.join("blob")), 0);
        assert_eq!(walk_files(&d.join("index")), 0);
        let mut s2 = FileStore::open(&d).unwrap().store;
        assert!(s2.load().is_empty());
        let _ = std::fs::remove_dir_all(d);
    }

    /// 죽은 이벤트가 쌓이면 열 때 압축된다 — 로그가 무한히 크지 않는다(DR-9).
    #[test]
    fn compaction_shrinks_log() {
        let d = tmp("compact");
        {
            let mut s = FileStore::open(&d).unwrap().store;
            for i in 0..80 {
                s.add(&item(i, "x", b"x"));
                s.remove(i);
            }
            s.add(&item(999, "산다", b"live"));
        }
        let mut s = FileStore::open(&d).unwrap().store;
        let items = s.load();
        assert_eq!(items.len(), 1);
        // 압축 후 다시 열면 이벤트는 살아 있는 항목 수뿐이다.
        let mut s2 = FileStore::open(&d).unwrap().store;
        let again = s2.load();
        assert_eq!(again.len(), 1);
        assert_eq!(s2.events, 1, "Add 1건으로 압축됐다");
        let _ = std::fs::remove_dir_all(d);
    }

    fn all_files(dir: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        let Ok(rd) = std::fs::read_dir(dir) else {
            return out;
        };
        for e in rd.filter_map(Result::ok) {
            let p = e.path();
            if p.is_dir() {
                out.extend(all_files(&p));
            } else {
                out.push(p);
            }
        }
        out
    }

    fn walk_files(dir: &Path) -> usize {
        all_files(dir).len()
    }

    /// ★ 섬네일 PNG blob 왕복(09-04 · EV_ADD3): add가 참조를 돌려주고, 재생하면 참조만(화소 없음) 복원 · 삭제하면 blob도 준다.
    #[test]
    fn thumb_png_blob_roundtrip() {
        let dir = tmp("thumb");
        let mut st = FileStore::open(&dir).expect("open").store;
        let mut it = item(1, "img", b"x");
        it.thumb_png = Some((3, 2, vec![0x89, b'P', b'N', b'G', 1, 2, 3, 4, 5]));
        let refs = st.add(&it);
        let (bid, len, tw, th) = refs.thumb.expect("thumb ref");
        assert_eq!((len, tw, th), (9, 3, 2));
        assert_eq!(
            st.read_blob_by_id(&bid).as_deref(),
            Some(&[0x89, b'P', b'N', b'G', 1, 2, 3, 4, 5][..])
        );
        drop(st);
        let mut st = FileStore::open(&dir).expect("reopen").store;
        let items = st.load();
        assert_eq!(items.len(), 1);
        assert!(items[0].thumb.is_none(), "화소는 인덱스에 없다");
        assert_eq!(items[0].thumb_ref, Some((bid, 9, 3, 2)));
        st.remove(1);
        assert!(st.read_blob_by_id(&bid).is_none(), "참조 0 → blob 삭제");
    }
}
