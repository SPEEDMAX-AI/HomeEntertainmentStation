use std::time::{Duration, Instant};

fn main() {
    let mut gilrs = match gilrs::Gilrs::new() {
        Ok(g) => g,
        Err(err) => {
            println!("GILRS_INIT_FAIL: {err}");
            return;
        }
    };
    for (id, gp) in gilrs.gamepads() {
        println!("PAD {id:?} name={} connected={}", gp.name(), gp.is_connected());
    }
    println!("GILRS_READY");
    let started = Instant::now();
    while started.elapsed() < Duration::from_secs(20) {
        while let Some(ev) = gilrs.next_event() {
            println!("EVENT {:?} {:?}", ev.event, ev.id);
        }
        std::thread::sleep(Duration::from_millis(4));
    }
    println!("PROBE_DONE");
}
