use crate::{BinExpr, DataType, Expr, ExprType, Function, Statement, StatementType, TokenOperation};
use anyhow::{anyhow, bail, Result};
use either::{Left, Right};

pub fn statements_to_c(stmts: &mut Vec<Statement>) -> Result<String> {
    let mut out = String::new();

    for stmt in stmts.iter() {
        match stmt.stmt_type {
            StatementType::FUNCTION => {
                let func = match &stmt.expr {
                    Right(func) => func,
                    Left(_) => bail!("Expected function definition"),
                };
                let return_type = func
                    .ret_type
                    .ok_or_else(|| anyhow!("Function {} has no declared return type", func.name))?;

                let mut body_stmts = func
                    .body
                    .clone()
                    .ok_or_else(|| anyhow!("Function {} has no body", func.name))?;
                let body = statements_to_c(&mut body_stmts)?;
                let params = func
                    .params
                    .as_ref()
                    .map(|params| {
                        params
                            .iter()
                            .map(|param| format!("{} {}", param.data_type.as_str(), param.name))
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default();

                out.push_str(&format!(
                    "{} {}({}) {{ {} }}",
                    return_type.as_str(),
                    func.name,
                    params,
                    body
                ));
            }

            StatementType::ASSIGN => {
                let identifier = stmt
                    .identifier
                    .as_deref()
                    .ok_or_else(|| anyhow!("Assignment is missing an identifier"))?;
                let value = match &stmt.expr {
                    Left(expr) => expr_to_c(expr)?,
                    Right(func) => function_call_to_c(func)?,
                };
                out.push_str(&format!("{} {} = {};", DataType::INT.as_str(), identifier, value));
            }

            StatementType::RETURN => match &stmt.expr {
                Left(expr) => out.push_str(&format!("return {};", expr_to_c(expr)?)),
                Right(func) => out.push_str(&format!("return {};", function_call_to_c(func)?)),
            },

            _ => bail!("Invalid statement: {:?}", stmt.stmt_type),
        }
    }

    Ok(out)
}

fn expr_to_c(expr: &Expr) -> Result<String> {
    match expr.variant {
        ExprType::Token => Ok(expr.as_token().val.clone()),
        ExprType::BinExpr => gen_bin_expr(expr.as_bin_expr()),
        ExprType::Statement => {
            let stmt = expr.as_statement();
            match stmt.stmt_type {
                StatementType::FUNC_CALL | StatementType::RETURN => match &stmt.expr {
                    Right(func) => function_call_to_c(func),
                    Left(_) => bail!("Expected function call expression"),
                },
                stmt_type => bail!("Unexpected expression statement: {:?}", stmt_type),
            }
        }
    }
}

fn function_call_to_c(func: &Function) -> Result<String> {
    let args = if let Some(args) = &func.args {
        args.iter()
            .map(expr_to_c)
            .collect::<Result<Vec<_>>>()?
            .join(", ")
    } else {
        func.params
            .as_ref()
            .map(|params| {
                params
                    .iter()
                    .map(|param| param.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default()
    };

    Ok(format!("{}({})", func.name, args))
}

fn gen_bin_expr(bin_expr: &BinExpr) -> Result<String> {
    let lhs = expr_to_c(&bin_expr.lhs)?;
    let rhs = expr_to_c(&bin_expr.rhs)?;
    let operation = match bin_expr.operation {
        TokenOperation::Add => "+",
        TokenOperation::Subtract => "-",
        TokenOperation::Multiply => "*",
        TokenOperation::Divide => "/",
        TokenOperation::NONE => bail!("Binary expression has no operator"),
    };

    Ok(format!("({} {} {})", lhs, operation, rhs))
}
