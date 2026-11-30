use clap::Parser;
use colored::Colorize;
use spurx_ipcalc::{calculate, display::print_calculation};
use std::io::{self, Write};
use std::process;

#[derive(Parser, Debug)]
#[command(
    name = "spurx-ipcalc",
    author = "Spurx",
    version,
    about = "A fast, cross-platform CLI subnet calculator for IPv4 and IPv6",
    long_about = "spurx-ipcalc computes network parameters, address ranges, usable hosts, \
binary representations, address scopes, and subnet divisions for IPv4 and IPv6."
)]
struct Cli {
    /// IP address with CIDR prefix (e.g. 192.168.0.0/24, 10.0.0.1, or 2001:db8::/32)
    #[arg(value_name = "CIDR")]
    cidr: Option<String>,

    /// Subnet netmask if IP was provided without CIDR (e.g. 255.255.255.0)
    #[arg(value_name = "NETMASK")]
    netmask: Option<String>,

    /// Split the network into smaller subnets with this new prefix length (e.g. --split 26)
    #[arg(short, long, value_name = "PREFIX")]
    split: Option<u8>,

    /// Output calculation results in JSON format
    #[arg(short, long)]
    json: bool,

    /// Disable colored terminal output
    #[arg(long)]
    no_color: bool,
}

/// Asks for a network on stdin. Returns None when the user wants to quit.
fn prompt_for_network() -> Option<String> {
    print!(
        "{}",
        "Enter IP / CIDR network (e.g., 192.168.1.0/24 or 2001:db8::/64): "
            .bold()
            .cyan()
    );
    io::stdout().flush().ok();

    let mut line = String::new();
    if io::stdin().read_line(&mut line).is_err() {
        exit_with_error("Error reading input from stdin.");
    }

    match line.trim() {
        "" | "exit" | "q" => None,
        network => Some(network.to_string()),
    }
}

fn exit_with_error(message: &str) -> ! {
    eprintln!("{}: {message}", "Error".red().bold());
    process::exit(1);
}

fn main() {
    let args = Cli::parse();

    if args.no_color {
        colored::control::set_override(false);
    }

    let network = match args.cidr {
        Some(network) => network,
        None => match prompt_for_network() {
            Some(network) => network,
            None => {
                println!("Exiting.");
                return;
            }
        },
    };

    let result = calculate(&network, args.netmask.as_deref(), args.split)
        .unwrap_or_else(|error| exit_with_error(&error));

    if args.json {
        match serde_json::to_string_pretty(&result) {
            Ok(json) => println!("{json}"),
            Err(error) => exit_with_error(&format!("Failed to serialize JSON: {error}")),
        }
    } else {
        print_calculation(&result);
    }
}
