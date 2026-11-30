pub mod display;
pub mod ipv4;
pub mod ipv6;
pub mod parser;
pub mod types;

use ipnet::IpNet;
use types::CalculationResult;

/// Perform subnet calculation given an input string and optional netmask and split prefix
pub fn calculate(
    input: &str,
    netmask: Option<&str>,
    split_prefix: Option<u8>,
) -> Result<CalculationResult, String> {
    match parser::parse_network_input(input, netmask)? {
        IpNet::V4(network) => {
            ipv4::calculate_ipv4(&network, input, split_prefix).map(CalculationResult::V4)
        }
        IpNet::V6(network) => {
            ipv6::calculate_ipv6(&network, input, split_prefix).map(CalculationResult::V6)
        }
    }
}
