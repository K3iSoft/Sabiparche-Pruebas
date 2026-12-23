pub fn mensaje() -> &'static str {
    "Sabiparche: segunda campana R652 operativa"
}

fn main() {
    println!("{}", mensaje());
}

#[cfg(test)]
mod tests {
    use super::mensaje;

    #[test]
    fn devuelve_el_mensaje_oficial() {
        assert_eq!(mensaje(), "Sabiparche: segunda campana R652 operativa");
    }
}
