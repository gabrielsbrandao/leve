mod pipeline;

fn main() {
    println!("leve {}", env!("CARGO_PKG_VERSION"));
}

#[cfg(test)]
mod testes {
    #[test]
    fn versao_publicada() {
        assert!(!env!("CARGO_PKG_VERSION").is_empty());
    }
}
