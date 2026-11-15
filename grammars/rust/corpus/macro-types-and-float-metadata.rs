#![settings(version = 1.80)]

#[rustversion::since(1.80)]
pub const fn versioned() -> usize { 1 }

#[settings(version = 2.50, nested(0.25, ratio = 0.75))]
type Comma = Token![,];

type Equals = syn::Token![=];
type Nested = wrap!({ [Token![,]] (u8, usize) });
type Empty = unit!();
type Braced = token_type! { u8 };
type Collected = Punctuated<Type, Token![,]>;
type Borrowed = &'static Token![,];
type Tuple = (Token![,], Token![=]);
type Factory = fn() -> Token![,];
type NamedFactory = fn() -> syn::Token![=];

fn parse_types(input: Parser, values: Values) {
    let comma = input.parse::<Token![,]>();
    let collected = values.collect::<Punctuated<Type, Token![,]>>();
    let callback: fn() -> Token![,] = factory;
}
