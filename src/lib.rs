#![doc = include_str!("../README.md")]

use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub enum Node {
    Operator(String, Box<Node>, Box<Node>),
    Parentheses(String, Box<Node>),
    Primitive(String),
    Placeholder(),
}

enum Operator {
    Operator(String, usize),
    Parenthesis(String),
}

pub struct Parser {
    priorities: HashMap<String, usize>,
    openings: HashMap<String, String>,
    closings: HashMap<String, String>,
}

impl Parser {
    pub fn new<'a>(operators: impl IntoIterator<Item = &'a str>) -> Self {
        let mut priorities: HashMap<String, usize> = HashMap::new();
        for (index, operator) in operators.into_iter().enumerate() {
            priorities.insert(operator.to_string(), index);
        }
        Parser {
            priorities,
            openings: HashMap::from([("(".to_string(), ")".to_string())]),
            closings: HashMap::from([(")".to_string(), "(".to_string())]),
        }
    }

    pub fn with_brackets<'a>(
        mut self,
        brackets: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Option<Self> {
        let mut openings: HashMap<String, String> = HashMap::new();
        let mut closings: HashMap<String, String> = HashMap::new();
        for (opening, closing) in brackets {
            let is_taken = |token: &str| {
                self.priorities.contains_key(token)
                    || openings.contains_key(token)
                    || closings.contains_key(token)
            };
            if opening == closing || is_taken(opening) || is_taken(closing) {
                return None;
            }
            openings.insert(opening.to_string(), closing.to_string());
            closings.insert(closing.to_string(), opening.to_string());
        }
        self.openings = openings;
        self.closings = closings;
        Some(self)
    }

    fn insert_placeholder(
        &self,
        stack_node: &mut Vec<Node>,
        token_before: Option<&str>,
        token_after: Option<&str>,
    ) {
        let needs_placeholder_after = match token_before {
            None => true,
            Some(token) => self.openings.contains_key(token) || self.priorities.contains_key(token),
        };
        let needs_placeholder_before = match token_after {
            None => true,
            Some(token) => self.closings.contains_key(token) || self.priorities.contains_key(token),
        };
        if needs_placeholder_after && needs_placeholder_before {
            stack_node.push(Node::Placeholder())
        }
    }

    fn pop_operator(stack_node: &mut Vec<Node>, stack_operator: &mut Vec<Operator>) -> Option<()> {
        match stack_operator.pop()? {
            Operator::Operator(label, _) => {
                let o2 = stack_node.pop()?;
                let o1 = stack_node.pop()?;
                let node = Node::Operator(label, Box::new(o1), Box::new(o2));
                stack_node.push(node);
                Some(())
            }
            _ => None,
        }
    }

    fn pop_operators_ge(
        stack_node: &mut Vec<Node>,
        stack_operator: &mut Vec<Operator>,
        priority0: usize,
    ) -> Option<()> {
        while let Some(&Operator::Operator(_, priority)) = stack_operator.last()
            && priority >= priority0
        {
            Self::pop_operator(stack_node, stack_operator)?;
        }
        Some(())
    }

    pub fn parse<'a>(&self, input: impl IntoIterator<Item = &'a str>) -> Option<Node> {
        let mut stack_node: Vec<Node> = Vec::new();
        let mut stack_operator: Vec<Operator> = Vec::new();
        let mut token_previous: Option<&str> = None;
        for token in input {
            self.insert_placeholder(&mut stack_node, token_previous, Some(token));
            if self.openings.contains_key(token) {
                stack_operator.push(Operator::Parenthesis(token.to_string()));
            } else if let Some(expected) = self.closings.get(token) {
                Self::pop_operators_ge(&mut stack_node, &mut stack_operator, 0)?;
                match stack_operator.pop()? {
                    Operator::Parenthesis(opening) if &opening == expected => {
                        let node = stack_node.pop()?;
                        stack_node.push(Node::Parentheses(opening, Box::new(node)));
                    }
                    _ => return None,
                }
            } else if let Some(&priority) = self.priorities.get(token) {
                Self::pop_operators_ge(&mut stack_node, &mut stack_operator, priority)?;
                let operator = Operator::Operator(token.to_string(), priority);
                stack_operator.push(operator);
            } else {
                stack_node.push(Node::Primitive(token.to_string()));
            }
            token_previous = Some(token);
        }
        self.insert_placeholder(&mut stack_node, token_previous, None);
        Self::pop_operators_ge(&mut stack_node, &mut stack_operator, 0)?;
        match stack_operator.is_empty() && stack_node.len() == 1 {
            true => stack_node.pop(),
            false => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_1() {
        let parser = Parser::new(["+", "*"]);
        assert_eq!(
            parser.parse(["1", "+", "2", "*", "3"]).unwrap(),
            Node::Operator(
                "+".to_string(),
                Box::new(Node::Primitive("1".to_string())),
                Box::new(Node::Operator(
                    "*".to_string(),
                    Box::new(Node::Primitive("2".to_string())),
                    Box::new(Node::Primitive("3".to_string()))
                ))
            )
        );
    }

    #[test]
    fn test_parse_2() {
        let parser = Parser::new(["+", "-", "*"]);
        assert_eq!(
            parser.parse(["-", "1", "*", "2", "+", "3"]).unwrap(),
            Node::Operator(
                "+".to_string(),
                Box::new(Node::Operator(
                    "-".to_string(),
                    Box::new(Node::Placeholder()),
                    Box::new(Node::Operator(
                        "*".to_string(),
                        Box::new(Node::Primitive("1".to_string())),
                        Box::new(Node::Primitive("2".to_string()))
                    ))
                )),
                Box::new(Node::Primitive("3".to_string()))
            )
        );
    }

    #[test]
    fn test_parse_3() {
        let parser = Parser::new(["+", "?", "*"]);
        assert_eq!(
            parser.parse(["1", "+", "2", "*", "3", "?"]).unwrap(),
            Node::Operator(
                "+".to_string(),
                Box::new(Node::Primitive("1".to_string())),
                Box::new(Node::Operator(
                    "?".to_string(),
                    Box::new(Node::Operator(
                        "*".to_string(),
                        Box::new(Node::Primitive("2".to_string())),
                        Box::new(Node::Primitive("3".to_string()))
                    )),
                    Box::new(Node::Placeholder())
                ))
            )
        );
    }

    #[test]
    fn test_parse_4() {
        let parser = Parser::new(["+", "*"]);
        assert_eq!(
            parser.parse(["(", "1", "+", "2", ")", "*", "3"]).unwrap(),
            Node::Operator(
                "*".to_string(),
                Box::new(Node::Parentheses(
                    "(".to_string(),
                    Box::new(Node::Operator(
                        "+".to_string(),
                        Box::new(Node::Primitive("1".to_string())),
                        Box::new(Node::Primitive("2".to_string()))
                    ))
                )),
                Box::new(Node::Primitive("3".to_string()))
            )
        );
    }

    #[test]
    fn test_parse_5() {
        let parser = Parser::new(["+", "-", "*"]);
        assert_eq!(
            parser
                .parse(["(", "-", "1", ")", "*", "2", "+", "3"])
                .unwrap(),
            Node::Operator(
                "+".to_string(),
                Box::new(Node::Operator(
                    "*".to_string(),
                    Box::new(Node::Parentheses(
                        "(".to_string(),
                        Box::new(Node::Operator(
                            "-".to_string(),
                            Box::new(Node::Placeholder()),
                            Box::new(Node::Primitive("1".to_string()))
                        ))
                    )),
                    Box::new(Node::Primitive("2".to_string()))
                )),
                Box::new(Node::Primitive("3".to_string()))
            )
        );
    }

    #[test]
    fn test_parse_6() {
        let parser = Parser::new(["+", "?", "*"]);
        assert_eq!(
            parser
                .parse(["1", "+", "2", "*", "(", "3", "?", ")"])
                .unwrap(),
            Node::Operator(
                "+".to_string(),
                Box::new(Node::Primitive("1".to_string())),
                Box::new(Node::Operator(
                    "*".to_string(),
                    Box::new(Node::Primitive("2".to_string())),
                    Box::new(Node::Parentheses(
                        "(".to_string(),
                        Box::new(Node::Operator(
                            "?".to_string(),
                            Box::new(Node::Primitive("3".to_string())),
                            Box::new(Node::Placeholder())
                        ))
                    )),
                ))
            )
        );
    }

    #[test]
    fn test_parse_7() {
        let parser = Parser::new(["*"]);
        assert_eq!(parser.parse(["p", "q", "*", "r", "s"]), None);
    }

    #[test]
    fn test_parse_reuse() {
        let parser = Parser::new(["+"]);
        assert_eq!(parser.parse(["(", "1", "+"]), None);
        assert_eq!(
            parser.parse(["2"]).unwrap(),
            Node::Primitive("2".to_string())
        );
    }

    #[test]
    fn test_parse_left_associative() {
        let parser = Parser::new(["-"]);
        assert_eq!(
            parser.parse(["1", "-", "2", "-", "3"]).unwrap(),
            Node::Operator(
                "-".to_string(),
                Box::new(Node::Operator(
                    "-".to_string(),
                    Box::new(Node::Primitive("1".to_string())),
                    Box::new(Node::Primitive("2".to_string()))
                )),
                Box::new(Node::Primitive("3".to_string()))
            )
        );
    }

    #[test]
    fn test_parse_unclosed_parenthesis() {
        let parser = Parser::new(["+"]);
        assert_eq!(parser.parse(["(", "1"]), None);
        assert_eq!(parser.parse(["(", "1", "+", "2"]), None);
    }

    #[test]
    fn test_parse_unopened_parenthesis() {
        let parser = Parser::new(["+"]);
        assert_eq!(parser.parse([")"]), None);
        assert_eq!(parser.parse(["1", ")"]), None);
        assert_eq!(parser.parse(["1", "+", "2", ")"]), None);
    }

    #[test]
    fn test_parse_adjacent_primitives() {
        let parser = Parser::new(["+"]);
        assert_eq!(parser.parse(["1", "(", "2", ")"]), None);
    }

    #[test]
    fn test_brackets_multiple_kinds() {
        let parser = Parser::new(["+", "*"])
            .with_brackets([("(", ")"), ("[", "]")])
            .unwrap();
        assert_eq!(
            parser
                .parse(["[", "(", "1", "+", "2", ")", "*", "3", "]"])
                .unwrap(),
            Node::Parentheses(
                "[".to_string(),
                Box::new(Node::Operator(
                    "*".to_string(),
                    Box::new(Node::Parentheses(
                        "(".to_string(),
                        Box::new(Node::Operator(
                            "+".to_string(),
                            Box::new(Node::Primitive("1".to_string())),
                            Box::new(Node::Primitive("2".to_string()))
                        ))
                    )),
                    Box::new(Node::Primitive("3".to_string()))
                ))
            )
        );
    }

    #[test]
    fn test_brackets_placeholder() {
        let parser = Parser::new(["-"]).with_brackets([("{", "}")]).unwrap();
        assert_eq!(
            parser.parse(["{", "-", "}"]).unwrap(),
            Node::Parentheses(
                "{".to_string(),
                Box::new(Node::Operator(
                    "-".to_string(),
                    Box::new(Node::Placeholder()),
                    Box::new(Node::Placeholder())
                ))
            )
        );
    }

    #[test]
    fn test_brackets_mismatched() {
        let parser = Parser::new(["+"])
            .with_brackets([("(", ")"), ("[", "]")])
            .unwrap();
        assert_eq!(parser.parse(["(", "1", "]"]), None);
        assert_eq!(parser.parse(["[", "(", "1", "]", ")"]), None);
    }

    #[test]
    fn test_brackets_replace_default() {
        let parser = Parser::new(["+"]).with_brackets([("[", "]")]).unwrap();
        assert_eq!(parser.parse(["(", "1", ")"]), None);
        assert_eq!(
            parser.parse(["("]).unwrap(),
            Node::Primitive("(".to_string())
        );
    }

    #[test]
    fn test_brackets_empty() {
        let parser = Parser::new(["+"]).with_brackets([]).unwrap();
        assert_eq!(
            parser.parse(["(", "+", ")"]).unwrap(),
            Node::Operator(
                "+".to_string(),
                Box::new(Node::Primitive("(".to_string())),
                Box::new(Node::Primitive(")".to_string()))
            )
        );
    }

    #[test]
    fn test_brackets_operator_conflict() {
        assert!(
            Parser::new(["+", "|"])
                .with_brackets([("|", ")")])
                .is_none()
        );
        assert!(
            Parser::new(["+", "|"])
                .with_brackets([("(", "|")])
                .is_none()
        );
    }

    #[test]
    fn test_brackets_duplicate_token() {
        assert!(Parser::new(["+"]).with_brackets([("|", "|")]).is_none());
        assert!(
            Parser::new(["+"])
                .with_brackets([("(", ")"), ("(", "]")])
                .is_none()
        );
        assert!(
            Parser::new(["+"])
                .with_brackets([("(", ")"), (")", "]")])
                .is_none()
        );
        assert!(
            Parser::new(["+"])
                .with_brackets([("(", ")"), ("[", ")")])
                .is_none()
        );
    }
}
