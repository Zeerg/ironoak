#![settings(enabled = false)]

#[tokio::test(start_paused = true)]
async fn paused() {
    let ready = true;
}

#[tokio::test(start_paused = false)]
async fn running() {
    let ready = false;
}

#[settings(enabled = true, disabled = false, nested(flag = true))]
fn nested() {}
