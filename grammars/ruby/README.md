# `ironoak-ruby`

**Ruby** (`.rb`, `.rake`, `.gemspec`, `Gemfile`, `Rakefile`) grammar tables for the **Ironoak** AArch64 and x86_64 assembly AST runtime.

Uses **ABI 2** (`ModeGrammar`) with MRI-inspired expression-state lexing (`expr_beg`, `expr_end`, `expr_end_sp`, `dot_mode`), dynamic `CAPTURE_STRIP_WHITESPACE` heredocs (`<<~EOF`, `<<-EOF`, `<<EOF`), nested paired and non-paired percent literals (`%w[]`, `%i[]`, `%q()`, `%Q()`, `%r{}`, `%r%...%`, `%x()`, `%()`), string/regex/heredoc `#{...}` interpolation, prefix vs postfix `if`/`unless`/`while`/`until`/`rescue`, Ruby 3.0+ endless methods (`def foo = expr`), `=begin ... =end`, and `__END__`. Validated at **99.92% clean parse (5,297 / 5,301 files)** across `rails/rails` and `rubocop/rubocop`.

## Usage

```rust
use ironoak::{Language, Parser};

let mut parser = Parser::new(Language::ruby());
let tree = parser.parse("class Greeter\n  def hi(name) = \"Hello #{name}\"\nend\n")?;
assert!(!tree.root().has_error());
# Ok::<(), ironoak::Error>(())
```

```sh
ironoak --language ruby grammars/ruby/corpus/valid.rb --stats
ironoak --language ruby --query '(method_definition) @m' grammars/ruby/corpus/valid.rb

# Dynamic extension
cargo build -p ironoak-ruby-extension --release
ironoak --grammar ./target/release/libironoak_ruby_extension.dylib grammars/ruby/corpus/valid.rb
```
