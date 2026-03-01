pub fn strict_policy() -> &'static str {
    include_str!("../../policies/strict.yaml")
}

pub fn balanced_policy() -> &'static str {
    include_str!("../../policies/balanced.yaml")
}

pub fn permissive_policy() -> &'static str {
    include_str!("../../policies/permissive.yaml")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::policy::parser::parse_policy_str;

    #[test]
    fn all_templates_parse() {
        parse_policy_str(strict_policy()).expect("strict policy should parse");
        parse_policy_str(balanced_policy()).expect("balanced policy should parse");
        parse_policy_str(permissive_policy()).expect("permissive policy should parse");
    }
}
