use oxygen::parser::Parser;

#[cfg(test)]
pub mod oxygen_tests {
    use oxygen::code_generator::statements_to_c;
    use oxygen::token::get_tokens;
    use super::*;

    #[test]
    pub fn should_create_basic_application_when_given_valid_input() {
        let input = "fn int main() { ret 0; }";

        let tokens = get_tokens(input).map_err(|e| e.to_string()).unwrap();
        let mut p = Parser {
            tokens,
        };

        let stmts = p.parse();
        assert!(stmts.is_ok());

        let res = statements_to_c(&mut stmts.unwrap());
        assert!(res.is_ok());

        assert_eq!(res.unwrap(), "int main() { return 0; }");
    }

    #[test]
    pub fn should_create_application_with_negative_return_val() {
        let input = "fn int main() { ret -2; }";

        let mut p = Parser {
            tokens: get_tokens(&input).map_err(|e| e.to_string()).unwrap(),
        };

        let stmts = p.parse();
        assert!(stmts.is_ok());

        let res = statements_to_c(&mut stmts.unwrap());
        assert!(res.is_ok());

        assert_eq!(res.unwrap(), "int main() { return -2; }");
    }

    #[test]
    pub fn should_return_error_with_invalid_input() {
        let input = "fn undefined_data_type main() { ret 0; }";
        let tokens = get_tokens(input).map_err(|e| e.to_string()).unwrap();
        let mut p = Parser {
            tokens,
        };

        assert!(p.parse().is_err());
    }

    #[test]
    pub fn should_create_function_returning_int_and_main_function_can_call_it() {
        let input = "fn int add(int a, int b) { ret a + b; } fn int main() { ret add(-1, 2); }";
        let tokens = get_tokens(input).map_err(|e| e.to_string()).unwrap();
        let mut p = Parser {
            tokens,
        };

        assert!(p.parse().is_ok());
    }
}