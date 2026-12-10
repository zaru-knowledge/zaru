// SPDX-License-Identifier: AGPL-3.0-only

//! The panic hook writes a fixed event (E0.4; red team 1, N5). Its own test
//! binary: the hook is process-wide.

use std::io::Write;
use std::sync::{Arc, Mutex};

use zaru_log::{DropCounter, MaxLevel, Schema, SchemaLayer, SharedWriter, with_layer};

#[derive(Clone, Default)]
struct Buf(Arc<Mutex<Vec<u8>>>);

impl Write for Buf {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(data);
        Ok(data.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn the_panic_hook_writes_a_fixed_event() {
    let buf = Buf::default();
    let writer: SharedWriter = Arc::new(Mutex::new(buf.clone()));
    let drops = Arc::new(DropCounter::default());
    zaru_log::install_panic_hook();
    let result = with_layer(
        SchemaLayer::new(writer, drops, MaxLevel::Info, Schema::new()),
        || {
            std::panic::catch_unwind(|| {
                panic!("peer 192.0.2.1 sent /v1/records/alice");
            })
        },
    );
    assert!(result.is_err());
    let text = String::from_utf8(buf.0.lock().unwrap().clone()).unwrap();
    assert_eq!(
        text,
        "{\"level\":\"error\",\"message\":\"a thread panicked\",\"error_kind\":\"panic\"}\n"
    );
}
