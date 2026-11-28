use ironoak::{Edit, Language, Parser};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut parser = Parser::new(Language::json());
    let old = parser.parse("[1,2,3,4,5]")?;
    let new = parser.reparse(
        "[1,2,3,40,5]",
        Edit {
            start_byte: 7,
            old_end_byte: 8,
            new_end_byte: 9,
        },
    )?;
    println!("before: {}", old.sexp());
    println!("after:  {}", new.sexp());
    println!("{:?}", new.statistics());
    Ok(())
}
