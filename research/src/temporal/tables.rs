//! The public input is a standard concatenated gzip stream, preserving every
//! historical member byte for byte. The adjacent byte-length index permits splitting.
use super::*;
pub(super) fn bundle(archive: &Path, dest: &Path) -> Result {
    fs::create_dir(dest)?;
    let mut f = output(&dest.join("tables.csv.gz"))?;
    let mut index = output(&dest.join("members.csv"))?;
    writeln!(index, "panel,bytes,sha256")?;
    for i in 0..128 {
        let path = archive.join("data").join(format!("{i:03}-tables.csv.gz"));
        let size = io::copy(&mut File::open(&path)?, &mut f)?;
        writeln!(index, "{i},{size},{}", digest(File::open(path)?)?)?;
    }
    f.flush()?;
    index.flush()?;
    Ok(())
}
pub(super) fn restore(src: &Path, manifest: &Path, dest: &Path) -> Result {
    fs::create_dir(dest)?;
    let raw = dest.join("raw");
    let data = dest.join("data");
    fs::create_dir(&raw)?;
    fs::create_dir(&data)?;
    let mut stream = BufReader::new(File::open(src.join("tables.csv.gz"))?);
    let mut count = 0;
    for line in BufReader::new(File::open(src.join("members.csv"))?)
        .lines()
        .skip(1)
    {
        let line = line?;
        let f: Vec<_> = line.split(',').collect();
        let i = n(f[0]);
        assert_eq!(i, count);
        count += 1;
        let path = data.join(format!("{i:03}-tables.csv.gz"));
        let size = f[1].parse()?;
        let mut dest = output(&path)?;
        assert_eq!(io::copy(&mut stream.by_ref().take(size), &mut dest)?, size);
        dest.flush()?;
        assert_eq!(digest(File::open(&path)?)?, f[2]);
        let mut csv = output(&raw.join(format!("{i:03}-tables.csv")))?;
        io::copy(&mut input(&path)?, &mut csv)?;
        csv.flush()?;
    }
    assert_eq!(count, 128);
    assert_eq!(stream.fill_buf()?.len(), 0);
    tables18(dest, manifest)
}
