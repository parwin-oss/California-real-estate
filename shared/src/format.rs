pub fn format_price(price: i64) -> String {
    let value = price.to_string();
    let mut formatted = String::with_capacity(value.len() + value.len() / 3 + 1);
    for (index, character) in value.chars().enumerate() {
        if index > 0 && (value.len() - index).is_multiple_of(3) {
            formatted.push(',');
        }
        formatted.push(character);
    }
    format!("${formatted}")
}

#[cfg(test)]
mod tests {
    use super::format_price;

    #[test]
    fn formats_prices_with_grouped_digits() {
        assert_eq!(format_price(1_250_000), "$1,250,000");
        assert_eq!(format_price(0), "$0");
    }
}
