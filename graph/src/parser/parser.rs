use super::nodes::{Root, Node, Way, Relation, Attribute, Member};

pub fn parse(filename: &str) -> std::io::Result<Root> {
    let file = std::fs::File::open(filename).unwrap();
    let mut parser = Parser::new(file);

    parser.parse_root()
}

const EIGHT_K: usize = 8192;

pub struct Parser<R: std::io::Read> {
    reader: std::io::BufReader<R>,
    buffer: Vec<u8>,
    pos: usize,
    eof: bool,
}

impl<R: std::io::Read> Parser<R> {
    fn new(reader: R) -> Self {
        Parser {
            reader: std::io::BufReader::new(reader),
            buffer: Vec::with_capacity(EIGHT_K),
            pos: 0,
            eof: false,
        }
    }

    fn load_buffer(&mut self) -> std::io::Result<()> {
        if self.eof { return Ok(()) } // nothing more to read
        let mut temp = vec![0; EIGHT_K]; // create a temporary buffer to load file into
        if self.pos > 0 { self.buffer.drain(0..self.pos); self.pos = 0; } // skip past consumed bytes
        let n = std::io::Read::read(&mut self.reader, &mut temp)?; // attempt to read from the buffered reader into the buffer
        {if n == 0 { // check if nothing was read, if so return set the eof flag
            self.eof = true;
        } else {  // otherwise; update parsers internal buffer to point to the temporary one
            self.buffer.extend_from_slice(&temp[..n]); 
        }}
        Ok(())
    }

    fn peek(&mut self) -> std::io::Result<Option<u8>> {
        if self.pos >= self.buffer.len() {
            self.load_buffer()?;
            if self.pos >= self.buffer.len() {
                return Ok(None);
            }
        }
        Ok(Some(self.buffer[self.pos]))
    }

    fn next(&mut self) -> std::io::Result<Option<u8>> {
        let bitty = self.peek()?;
        if bitty.is_some() {
            self.pos += 1;
        }
        Ok(bitty)
    }

    fn skip_whitespace(&mut self) -> std::io::Result<()> {
        loop {
            match self.peek()? {
                Some(b' ' | b'\n' | b'\t' | b'\r') => { self.pos += 1; }
                _ => break,
            }
        }
        Ok(())
    }

    fn parse_until(&mut self, until: u8) -> std::io::Result<String> {
        let mut result = Vec::new();
        
        loop {
            let bitty = self.next()?;
            match bitty {
                Some(x) if x == until => break,
                Some(x) => result.push(x),
                None => {
                    //println!("DEBUG: reached EOF while looking for '{}'", until as char);
                    break;
                }
            }  
        }
        let s = String::from_utf8(result).unwrap_or_else(|_| String::new());
        // println!("DEBUG: parse_until('{}') -> '{}'", until as char, s);
        Ok(s)
    }

    fn matches(&mut self, s: &[u8]) -> std::io::Result<bool> {
        for (i, &expected) in s.iter().enumerate() {

            if self.pos + i >= self.buffer.len() {
                self.load_buffer()?;
                if self.pos + i >= self.buffer.len() {
                    return Ok(false);
                }
            }
            if self.buffer[self.pos + i] != expected {
                return Ok(false);
            }
        }
        Ok(true)
    }

    
    fn expect(&mut self, s: &[u8]) -> std::io::Result<()> {
        if self.matches(s)? {
            self.pos += s.len();
            Ok(())
        } else {
            Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("Expected {:?} at position {}", String::from_utf8_lossy(s), self.pos)
            ))
        }
    }
    

    fn parse_attribute(&mut self) -> std::io::Result<Attribute> {
        let _ = self.skip_whitespace()?;
        let key = self.parse_until(b'=')?;
        self.expect(b"\"")?;
        let value = self.parse_until(b'"')?;
        let _ = self.skip_whitespace()?;

        //println!("DEBUG: parsing attribute: key='{}', value='{}'", key, value);
        Ok(
            Attribute {
                key, value
            }
        )
    }

    fn parse_attributes(&mut self) -> std::io::Result<Vec<Attribute>> {
        let mut attrs = Vec::new();
        
        loop {
            let _ = self.skip_whitespace()?;

            match self.peek()? {
                Some(b'/' | b'>') => break,
                Some(_) => {
                    attrs.push(self.parse_attribute()?)
                },
                None => break
            }
        }
        Ok(attrs)
    }

    fn parse_tag(&mut self) -> std::io::Result<Attribute> {
        
        self.expect(b"<tag")?;
        let _ = self.skip_whitespace()?;
        let k = self.parse_attribute()?;
        let _ = self.skip_whitespace()?;
        let v = self.parse_attribute()?;
        let _ = self.skip_whitespace()?;
        self.expect(b"/>")?;

        Ok(
            Attribute {
                key: k.value,
                value: v.value
            }
        )
    }

    fn parse_node_ref(&mut self) -> std::io::Result<i64> {

        let _ = self.skip_whitespace()?;

        self.expect(br"<nd")?;
        let _ = self.skip_whitespace()?;

        let node_ref = self.parse_attribute()?;

        let _ = self.skip_whitespace()?;

        self.expect(br"/>")?;

        if node_ref.key == "ref" {
            return Ok(node_ref.value.parse().unwrap());
        }

        Ok(-1)
    }

    fn parse_member(&mut self) -> std::io::Result<Member> {

        let mut ref_id = 0;
        let mut ref_type = String::new();
        let mut role = String::new();

        let _ = self.skip_whitespace()?;

        self.expect(br"<member")?;

       let _ = self.skip_whitespace()?;

       let attrs = self.parse_attributes()?;

       let _ = self.skip_whitespace()?;

       self.expect(br"/>")?;

       let _ = self.skip_whitespace()?;

       for a in &attrs {
            match a.key.as_str() {
                "ref" => ref_id = a.value.parse().unwrap(),
                "type" => ref_type = a.value.clone(),
                "role" => role = a.value.clone(),
                _ => {}
            }
       }

       Ok(
            Member {
                ref_id, ref_type, role
            }
       )

    }


    fn parse_node(&mut self) -> std::io::Result<Node> {
        let mut id = 0; 
        let mut lat = 0.0; 
        let mut lon = 0.0; 
        let mut version = Some(-1);

        let _ = self.skip_whitespace()?;
        self.expect(br"<node")?;
        let _ = self.skip_whitespace()?;

        let attrs = self.parse_attributes()?;

       for a in &attrs {
            match a.key.as_str() {
                "id" => id = a.value.parse().unwrap(),
                "lat" => lat = a.value.parse().unwrap(),
                "lon" => lon = a.value.parse().unwrap(),
                "version" => version = Some(a.value.parse().unwrap()),
                _ => {}
            }
        }

        if self.matches(br#"/>"#)? {
            self.expect(br#"/>"#)?;
            return Ok(Node { id, lat, lon, version, tags: std::collections::HashMap::new() });
        }
        
        self.expect(br#">"#)?;

        let mut tags = std::collections::HashMap::new();

        loop {

            let _ = self.skip_whitespace()?;

            if self.matches(br"</node>")? {
                self.expect(br"</node>")?;
                break;
            }

            if self.matches(br"<tag")? {
                let tag = self.parse_tag()?;
                tags.insert(tag.key, tag.value);
                
            } else {
                self.next()?;
            }
        }
        
        Ok(
            Node {
                id, lat, lon, version, tags
            }
        )
    }

    fn parse_way(&mut self) -> std::io::Result<Way> {
        let mut id = 0; 
        let mut version = Some(-1);
        

        let _ = self.skip_whitespace()?;
        self.expect(b"<way")?;
        let _ = self.skip_whitespace()?;

        let attrs = self.parse_attributes()?;

        for a in &attrs {
            match a.key.as_str() {
                "id" => id = a.value.parse().unwrap(),
                "version" => version = Some(a.value.parse().unwrap()),
                _ => {}
            }
        }

        self.expect(br">")?;

        let mut refs = Vec::new();
        let mut tags = std::collections::HashMap::new();

        loop {
            let _ = self.skip_whitespace()?;

            if self.matches(br"</way>")? {
                self.expect(br"</way>")?;
                break;
            }

            if self.matches(br"<nd")? {
                refs.push(self.parse_node_ref()?);
            }
            else if self.matches(br"<tag")? {
                let tag = self.parse_tag()?;
                tags.insert(tag.key, tag.value);
            }
            else {
                self.next()?;
            }
        }

        let closed = refs[0] == refs[refs.len() - 1];

        Ok (
            Way {
                id, version, refs, tags, closed
            }
        )
    }

    fn parse_relation(&mut self) -> std::io::Result<Relation> {
        let mut id = 0; 
        let mut version = Some(-1);
        let mut visible = false;

        let _ = self.skip_whitespace()?;

        self.expect(br"<relation")?;

        let attrs = self.parse_attributes()?;

        for a in &attrs {
            match a.key.as_str() {
                "id" => id = a.value.parse().unwrap(),
                "version" => version = Some(a.value.parse().unwrap()),
                "visible" => visible = a.value.as_bytes() == br"true",
                _ => {}
            }
        }

        let _ = self.skip_whitespace()?;
        self.expect(br">")?;
        let _ = self.skip_whitespace()?;

        let mut members = Vec::new();
        let mut tags = std::collections::HashMap::new();

        loop {

            let _ = self.skip_whitespace()?;

            if self.matches(br"</relation>")? {
                self.expect(br"</relation>")?;
                break;
            }

            if self.matches(br"<member")? {
                members.push(self.parse_member()?);
            }
            else if self.matches(br"<tag")? {
                let tag = self.parse_tag()?;
                tags.insert(tag.key, tag.value);
            }
            else {
                self.next()?;
            }
        }

        Ok(
            Relation {
                id, version, visible, members, tags
            }
        )
    }

    fn parse_root(&mut self) -> std::io::Result<Root> {
        let mut generator = String::new();
        let mut version = 0.0;

        self.expect(br"<osm")?;
        let _ = self.skip_whitespace()?;
        let attrs = self.parse_attributes()?;

        for a in &attrs {
            //println!("DEBUG: parsing attribute: key='{}', value='{}'", a.key, a.value);
            match a.key.as_str() {
                "generator" => generator = a.value.clone(),
                "version" => version = a.value.parse().unwrap(),
                _ => {}
            }
        }
        let _ = self.skip_whitespace()?;
        self.expect(br">")?;
        let _ = self.skip_whitespace()?;

        let mut ways = std::collections::HashMap::new();
        let mut nodes = std::collections::HashMap::new();
        let mut relations = Vec::new();

        loop {
            if self.matches(br"</osm>")? {
                break;
            }

            if self.matches(br"<node")? {
                let node = self.parse_node()?;
                nodes.insert(node.id, node);
            }
            else if self.matches(br"<way")? {
                let way = self.parse_way()?;
                ways.insert(way.id, way);
            }
            else if self.matches(br"<relation")? {
                relations.push(self.parse_relation()?);
            }
            else {
                self.next()?;
            }
        }
        self.expect(br"</osm>")?;

        Ok(
            Root {
                version, generator, ways, nodes, relations, tags: std::collections::HashMap::new()
            }
        )

    }

}