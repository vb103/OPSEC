use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};

#[derive(Debug)]
pub struct MapRegion {
    pub start: u64,
    pub end: u64,
    pub readable: bool,
    pub name: String,
}

pub fn dump_regions_sparse(
    pid: u32,
    regions: &[MapRegion],
    out_path: &str,
    chunk_size: usize,
) -> io::Result<u64> {
    let mut mem = OpenOptions::new()
        .read(true)
        .open(format!("/proc/{pid}/mem"))?;
    let mut out = File::create(out_path)?;
    let page_size = 4096usize;
    let mut buf = vec![0u8; chunk_size.max(page_size)];
    let mut written_total = 0u64;

    for r in regions.iter().filter(|r| r.readable && r.end > r.start) {
        let mut cursor = r.start;
        while cursor < r.end {
            let remain = (r.end - cursor) as usize;
            let step = remain.min(buf.len());

            match read_at_with_fallback(&mut mem, cursor, &mut buf[..step], page_size) {
                Ok(n) if n > 0 => {
                    out.seek(SeekFrom::Start(cursor))?;
                    out.write_all(&buf[..n])?;
                    written_total += n as u64;
                    cursor += n as u64;
                }
                _ => {
                    // 不可读页跳过，保持偏移对齐
                    let skip = (page_size as u64).min(r.end - cursor);
                    cursor += skip;
                }
            }
        }
    }
    Ok(written_total)
}

fn read_at_with_fallback(
    mem: &mut File,
    addr: u64,
    dst: &mut [u8],
    page_size: usize,
) -> io::Result<usize> {
    mem.seek(SeekFrom::Start(addr))?;
    match mem.read(dst) {
        Ok(n) if n > 0 => Ok(n),
        _ => {
            // 退化为单页探测，隔离坏页/保护页
            let probe_len = dst.len().min(page_size);
            mem.seek(SeekFrom::Start(addr))?;
            mem.read(&mut dst[..probe_len])
        }
    }
}
