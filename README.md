# suzuran

An operator-precedence parser based on the Shunting Yard algorithm

```rust
let parser = suzuran::Parser::new(["+", "*"]);
assert_eq!(
    format!("{:?}", parser.parse(["1", "+", "2", "*", "3"]).unwrap()),
    r#"Operator("+", Primitive("1"), Operator("*", Primitive("2"), Primitive("3")))"#
);

let parser = suzuran::Parser::new(["+", "-", "*"]);
assert_eq!(
    format!("{:?}", parser.parse(["-", "(", "1", "+", "2", ")", "*", "3"]).unwrap()),
    r#"Operator("-", Placeholder, Operator("*", Parentheses("(", Operator("+", Primitive("1"), Primitive("2"))), Primitive("3")))"#
);
```

Bracket pairs can be configured with `with_brackets`, which replaces the default `("(", ")")`.
It returns `None` if a bracket token is also an operator or is used more than once.

```rust
let parser = suzuran::Parser::new(["+", "*"])
    .with_brackets([("(", ")"), ("[", "]")])
    .unwrap();
assert_eq!(
    format!("{:?}", parser.parse(["[", "1", "+", "2", "]", "*", "3"]).unwrap()),
    r#"Operator("*", Parentheses("[", Operator("+", Primitive("1"), Primitive("2"))), Primitive("3"))"#
);
assert_eq!(parser.parse(["(", "1", "]"]), None);
```
