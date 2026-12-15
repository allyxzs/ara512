//! JSON mínimo (parser + escape) só com stdlib — sem crates externas.

#[derive(Debug, Clone, PartialEq)]
pub enum Valor {
    Nulo,
    Bool(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Valor>),
    Objeto(Vec<(String, Valor)>),
}

impl Valor {
    pub fn get(&self, chave: &str) -> Option<&Valor> {
        match self {
            Valor::Objeto(pares) => pares.iter().find(|(k, _)| k == chave).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn texto(&self) -> Option<&str> {
        match self {
            Valor::Texto(s) => Some(s),
            _ => None,
        }
    }
    pub fn lista(&self) -> Option<&[Valor]> {
        match self {
            Valor::Lista(l) => Some(l),
            _ => None,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        match self {
            Valor::Numero(n) => Some(*n),
            _ => None,
        }
    }
    pub fn booleano(&self) -> Option<bool> {
        match self {
            Valor::Bool(b) => Some(*b),
            _ => None,
        }
    }
    pub fn textos(&self) -> Vec<String> {
        self.lista()
            .map(|l| l.iter().filter_map(|v| v.texto().map(str::to_string)).collect())
            .unwrap_or_default()
    }
}

pub fn escapar(s: &str) -> String {
    let mut saida = String::with_capacity(s.len() + 2);
    saida.push('"');
    for c in s.chars() {
        match c {
            '"' => saida.push_str("\\\""),
            '\\' => saida.push_str("\\\\"),
            '\n' => saida.push_str("\\n"),
            '\r' => saida.push_str("\\r"),
            '\t' => saida.push_str("\\t"),
            c if (c as u32) < 0x20 => saida.push_str(&format!("\\u{:04x}", c as u32)),
            c => saida.push(c),
        }
    }
    saida.push('"');
    saida
}

pub fn lista_textos(itens: &[String]) -> String {
    let partes: Vec<String> = itens.iter().map(|s| escapar(s)).collect();
    format!("[{}]", partes.join(","))
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn pular_espacos(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
    fn espiar(&mut self) -> Result<u8, String> {
        self.pular_espacos();
        self.bytes.get(self.pos).copied().ok_or_else(|| "fim inesperado do JSON".to_string())
    }
    fn esperar(&mut self, b: u8) -> Result<(), String> {
        if self.espiar()? == b {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!("esperado '{}' na posição {}", b as char, self.pos))
        }
    }
    fn valor(&mut self) -> Result<Valor, String> {
        match self.espiar()? {
            b'{' => {
                self.pos += 1;
                let mut pares = Vec::new();
                if self.espiar()? == b'}' {
                    self.pos += 1;
                    return Ok(Valor::Objeto(pares));
                }
                loop {
                    let chave = match self.valor()? {
                        Valor::Texto(s) => s,
                        _ => return Err("chave de objeto precisa ser texto".into()),
                    };
                    self.esperar(b':')?;
                    let v = self.valor()?;
                    pares.push((chave, v));
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b'}' => {
                            self.pos += 1;
                            return Ok(Valor::Objeto(pares));
                        }
                        _ => return Err(format!("esperado ',' ou '}}' na posição {}", self.pos)),
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                let mut itens = Vec::new();
                if self.espiar()? == b']' {
                    self.pos += 1;
                    return Ok(Valor::Lista(itens));
                }
                loop {
                    itens.push(self.valor()?);
                    match self.espiar()? {
                        b',' => self.pos += 1,
                        b']' => {
                            self.pos += 1;
                            return Ok(Valor::Lista(itens));
                        }
                        _ => return Err(format!("esperado ',' ou ']' na posição {}", self.pos)),
                    }
                }
            }
            b'"' => Ok(Valor::Texto(self.texto()?)),
            b't' => self.literal("true", Valor::Bool(true)),
            b'f' => self.literal("false", Valor::Bool(false)),
            b'n' => self.literal("null", Valor::Nulo),
            _ => self.numero(),
        }
    }
    fn literal(&mut self, palavra: &str, valor: Valor) -> Result<Valor, String> {
        if self.bytes[self.pos..].starts_with(palavra.as_bytes()) {
            self.pos += palavra.len();
            Ok(valor)
        } else {
            Err(format!("literal inválido na posição {}", self.pos))
        }
    }
    fn numero(&mut self) -> Result<Valor, String> {
        let inicio = self.pos;
        while self.pos < self.bytes.len()
            && matches!(self.bytes[self.pos], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E')
        {
            self.pos += 1;
        }
        let trecho = std::str::from_utf8(&self.bytes[inicio..self.pos]).unwrap_or("");
        trecho
            .parse::<f64>()
            .map(Valor::Numero)
            .map_err(|_| format!("número inválido: {trecho:?}"))
    }
    fn texto(&mut self) -> Result<String, String> {
        self.esperar(b'"')?;
        let mut saida = String::new();
        loop {
            let b = *self.bytes.get(self.pos).ok_or("texto sem fechamento")?;
            self.pos += 1;
            match b {
                b'"' => return Ok(saida),
                b'\\' => {
                    let e = *self.bytes.get(self.pos).ok_or("escape incompleto")?;
                    self.pos += 1;
                    match e {
                        b'"' => saida.push('"'),
                        b'\\' => saida.push('\\'),
                        b'/' => saida.push('/'),
                        b'n' => saida.push('\n'),
                        b'r' => saida.push('\r'),
                        b't' => saida.push('\t'),
                        b'b' => saida.push('\u{0008}'),
                        b'f' => saida.push('\u{000C}'),
                        b'u' => {
                            let hex = self.bytes.get(self.pos..self.pos + 4)
                                .ok_or("\\u incompleto")?;
                            let codigo = u32::from_str_radix(
                                std::str::from_utf8(hex).map_err(|_| "\\u inválido")?, 16)
                                .map_err(|_| "\\u inválido")?;
                            self.pos += 4;
                            // pares substitutos (surrogates) viram o caractere composto
                            if (0xD800..0xDC00).contains(&codigo)
                                && self.bytes.get(self.pos..self.pos + 2) == Some(b"\\u")
                            {
                                let hex2 = &self.bytes[self.pos + 2..self.pos + 6];
                                if let Ok(baixo) = u32::from_str_radix(
                                    std::str::from_utf8(hex2).unwrap_or(""), 16)
                                {
                                    self.pos += 6;
                                    let composto = 0x10000
                                        + ((codigo - 0xD800) << 10)
                                        + (baixo - 0xDC00);
                                    saida.push(char::from_u32(composto).unwrap_or('\u{FFFD}'));
                                    continue;
                                }
                            }
                            saida.push(char::from_u32(codigo).unwrap_or('\u{FFFD}'));
                        }
                        _ => return Err("escape inválido".into()),
                    }
                }
                _ => {
                    // reconstrói o caractere UTF-8 a partir do byte inicial
                    let mut buf = vec![b];
                    while self.pos < self.bytes.len()
                        && (self.bytes[self.pos] & 0xC0) == 0x80
                    {
                        buf.push(self.bytes[self.pos]);
                        self.pos += 1;
                    }
                    saida.push_str(&String::from_utf8_lossy(&buf));
                }
            }
        }
    }
}

pub fn analisar(entrada: &str) -> Result<Valor, String> {
    let mut p = Parser { bytes: entrada.as_bytes(), pos: 0 };
    let v = p.valor()?;
    p.pular_espacos();
    if p.pos != p.bytes.len() {
        return Err(format!("lixo após o JSON na posição {}", p.pos));
    }
    Ok(v)
}
