use crate::types::{CalculationResult, MAX_DISPLAYED_SUBNETS, Ipv4CalculationResult, Ipv6CalculationResult};
use colored::Colorize;

pub fn print_calculation(result: &CalculationResult) {
    match result {
        CalculationResult::V4(v4) => print_ipv4(v4),
        CalculationResult::V6(v6) => print_ipv6(v6),
    }
}

fn print_header(title: &str) {
    println!("\n{}", format!("=== {title} ===").bold().cyan());
}

fn print_row(label: &str, value: &str) {
    println!("  {:<22} : {}", label.bright_black(), value.bold());
}

fn print_ipv4(result: &Ipv4CalculationResult) {
    print_header("IPv4 Subnet Calculation");
    print_row("Input", &result.input);
    print_row(
        "CIDR Prefix",
        &format!("/{}", result.prefix_len).bright_yellow(),
    );
    print_row("Network Address", &result.network_address.to_string().green());
    print_row(
        "Broadcast Address",
        &result.broadcast_address.to_string().green(),
    );
    print_row("Subnet Netmask", &result.netmask.to_string());
    print_row("Wildcard (Hostmask)", &result.wildcard_mask.to_string());

    print_header("Capacity & Host Range");
    if let (Some(first), Some(last)) = (result.first_usable_host, result.last_usable_host) {
        if first == last {
            print_row("Usable Host", &first.to_string().bright_cyan());
        } else {
            print_row(
                "Usable Host Range",
                &format!(
                    "{} - {}",
                    first.to_string().bright_cyan(),
                    last.to_string().bright_cyan()
                ),
            );
        }
    } else {
        print_row("Usable Host Range", "None");
    }

    let usable_str = format_with_commas(result.usable_hosts.into());
    let total_str = format_with_commas(result.total_addresses.into());
    print_row("Usable Hosts", &usable_str.bright_green());
    print_row("Total Addresses", &total_str);
    if let Some(note) = &result.host_range_note {
        print_row("Host Note", &note.bright_magenta());
    }

    print_header("Classification");
    print_row("Address Class", &result.ip_class);
    print_row("Scope / Type", &result.scope.bright_yellow());

    print_header("Representations");
    print_row("Integer (Decimal)", &result.integer_id.to_string());
    print_row("Hexadecimal", &result.ip_hex);
    print_row("IP Binary", &result.ip_binary);
    print_row("Netmask Binary", &result.netmask_binary);
    print_row("Wildcard Binary", &result.wildcard_binary);

    if let Some(subnets) = &result.subnets {
        let total_count = result.total_subnets_count.unwrap_or(subnets.len() as u64);
        print_header(&format!(
            "Subnet Division (Total: {} subnets)",
            format_with_commas(total_count.into())
        ));

        println!(
            "  {:<4} {:<18} {:<16} {:<33} {:<16} {:<10}",
            "#".bright_black(),
            "CIDR".cyan().bold(),
            "Network".bright_black(),
            "Usable Range".bright_black(),
            "Broadcast".bright_black(),
            "Hosts".bright_black()
        );
        println!("  {}", "-".repeat(102).bright_black());

        for subnet in subnets {
            let range_str = match (subnet.first_usable_host, subnet.last_usable_host) {
                (Some(first), Some(last)) if first == last => first.to_string(),
                (Some(first), Some(last)) => format!("{first} - {last}"),
                _ => "N/A".to_string(),
            };
            println!(
                "  {:<4} {:<18} {:<16} {:<33} {:<16} {:<10}",
                subnet.subnet_index,
                subnet.cidr.green().bold(),
                subnet.network_address,
                range_str,
                subnet.broadcast_address,
                format_with_commas(subnet.usable_hosts.into())
            );
        }

        if total_count > subnets.len() as u64 {
            println!(
                "  {}",
                format!(
                    "... and {} more subnets omitted from display.",
                    total_count - subnets.len() as u64
                )
                .italic()
                .bright_black()
            );
        }
    }
    println!();
}

fn print_ipv6(result: &Ipv6CalculationResult) {
    print_header("IPv6 Subnet Calculation");
    print_row("Input", &result.input);
    print_row(
        "CIDR Prefix",
        &format!("/{}", result.prefix_len).bright_yellow(),
    );
    print_row("Network Address", &result.network_address.to_string().green());
    print_row("Compressed Format", &result.compressed.green());
    print_row("Expanded Format", &result.expanded);
    print_row("Subnet Netmask", &result.netmask);

    print_header("Capacity & Address Range");
    print_row(
        "First Address",
        &result.first_address.to_string().bright_cyan(),
    );
    print_row("Last Address", &result.last_address.to_string().bright_cyan());
    print_row(
        "Total Addresses",
        &result.total_addresses_formatted.bright_green(),
    );
    if let Some(note) = &result.host_range_note {
        print_row("Scope Note", &note.bright_magenta());
    }

    print_header("Classification");
    print_row("Scope / Type", &result.scope.bright_yellow());

    if let Some(subnets) = &result.subnets {
        let count_display = result.total_subnets_count.as_deref().unwrap_or("N/A");
        print_header(&format!("Subnet Division (Total: {count_display} subnets)"));

        println!(
            "  {:<4} {:<32} {:<38} {:<38}",
            "#".bright_black(),
            "CIDR".cyan().bold(),
            "First Address".bright_black(),
            "Last Address".bright_black()
        );
        println!("  {}", "-".repeat(116).bright_black());

        for subnet in subnets {
            println!(
                "  {:<4} {:<32} {:<38} {:<38}",
                subnet.subnet_index,
                subnet.cidr.green().bold(),
                subnet.first_address,
                subnet.last_address
            );
        }

        if let Some(total_subnets) = &result.total_subnets_count {
            if subnets.len() == MAX_DISPLAYED_SUBNETS {
                println!(
                    "  {}",
                    format!("... displaying first {MAX_DISPLAYED_SUBNETS} of {total_subnets} subnets.")
                        .italic()
                        .bright_black()
                );
            }
        }
    }
    println!();
}

pub fn format_with_commas(number: u128) -> String {
    let digits = number.to_string();
    let mut result = String::new();
    let length = digits.len();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (length - index).is_multiple_of(3) {
            result.push(',');
        }
        result.push(digit);
    }
    result
}
