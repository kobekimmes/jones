
#[derive(Debug)]
pub struct Root {
    pub version: f64,
    pub ways: std::collections::HashMap<i64, Way>,
    pub nodes: std::collections::HashMap<i64, Node>,
    pub relations: Vec<Relation>,
    pub generator: String,
    pub tags: std::collections::HashMap<String, String>,
}

#[derive(Debug, serde::Serialize, Clone)]
pub struct Node {
    pub id: i64,
    pub lat: f64,
    pub lon: f64,
    pub version: Option<i64>,
    pub tags: std::collections::HashMap<String, String>,
}

#[derive(Debug)]
pub struct Way {
    pub id: i64,
    pub refs: Vec<i64>,
    pub tags: std::collections::HashMap<String, String>,
    pub version: Option<i64>,
    pub closed: bool,
}

#[derive(Debug)]
pub struct Relation {
    pub id: i64,
    pub tags: std::collections::HashMap<String, String>,
    pub members: Vec<Member>,
    pub version: Option<i64>,
    pub visible: bool,
}

#[derive(Debug)]
pub struct Member {
    pub ref_id: i64,
    pub ref_type: String,
    pub role: String,
}


#[derive(Debug)]
pub struct Attribute {
    pub key: String,
    pub value: String
}


impl std::fmt::Display for Root {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(
            f, "<Root:
                  version={}, 
                  generator={},
                  nodes={:#?},
                  ways={:#?},
                  relations={:#?},
                \r>", 
            self.version, self.generator, self.nodes, self.ways, self.relations
        )
    }
}

impl std::fmt::Display for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<Node: id={}, lat={}, lon={}, version={}>\n", self.id, self.lat, self.lon, self.version.unwrap())
    }
}


impl std::fmt::Display for Way {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<Way: id={}, refs={:#?}, tags={:#?}, closed={}>\n", self.id, self.refs, self.tags, self.closed)
    }
}


impl std::fmt::Display for Relation {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<Relation: id={}, members={:#?}, tags={:#?}, visible={}>\n", self.id, self.members, self.tags, self.visible)
    }
}


impl std::fmt::Display for Member {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "<Member: ref={}, type={:#?}, role={}>\n", self.ref_id, self.ref_type, self.role)
    }
}


impl Root {

}