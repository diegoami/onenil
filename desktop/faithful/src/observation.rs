//! Publish a complete window observation for a separate diagnostic reader.

use std::{fs, io, path::Path, thread, time::Duration};

pub(crate) fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, bytes)?;
    let mut retries = 20;
    loop {
        let result = fs::rename(&temporary, path);
        // [measured: T293] A Windows reader can briefly block replacement of the
        // previous page, even with delete sharing. Retain the complete staged page.
        let sharing = matches!(
            result.as_ref().err().and_then(|e| e.raw_os_error()),
            Some(5 | 32)
        );
        if !cfg!(windows) || !sharing || retries == 0 {
            return result;
        }
        retries -= 1;
        thread::sleep(Duration::from_millis(5));
    }
}
