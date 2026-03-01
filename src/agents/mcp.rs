/// Print MCP server configuration instructions.
pub fn print_instructions(jwt_token: &str) {
    println!("MCP Server Configuration");
    println!("========================");
    println!();
    println!("Set the following in your MCP server configuration:");
    println!();
    println!("  API Base URL:  http://localhost:9147");
    println!(
        "  Authorization: Bearer {}",
        &jwt_token[..40.min(jwt_token.len())]
    );
    println!("  ...(truncated)");
    println!();
    println!("The lameduck proxy will intercept all API calls and enforce");
    println!("your policy before forwarding to the real service.");
}
