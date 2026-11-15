struct Local;

trait HasOutput {
    type Output;
}

fn build(flag: bool) {
    let selected = if flag { 1 } else { 2 };
    let extracted = if let Some(value) = Some(3) { value } else { 0 };

    impl HasOutput for Local {
        type Output = ();
    }
}
