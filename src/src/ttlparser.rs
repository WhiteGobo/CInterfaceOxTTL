use std::io::Read;
use oxttl::turtle::{ReaderTurtleParser, TurtleParser};
use oxiri::IriParseError;

pub struct TTLConfig{
    base_iri: Option<String>,
}

impl TTLConfig {
    pub fn new() -> Self {
        Self {
            base_iri: None,
        }
    }
    pub fn set_base_iri(&mut self, base_iri: &str){
        self.base_iri = Some(base_iri.to_owned());
    }
    pub fn decorate_reader<'a, R: Read>(
        &'a self, mut parser: ReaderTurtleParser<R>)
        -> ReaderTurtleParser<R>
    {
        //parser = self.decorate_with_callback(parser);
        parser
    }

    pub fn decorate_parser(&self, mut parser: TurtleParser)
        -> Result<TurtleParser, IriParseError>
    {
        match self.base_iri {
            Some(ref base_iri) => {
                match parser.with_base_iri(base_iri){
                    Err(e) => {return Err(e);}
                    Ok(x) => {
                        parser = x;
                    },
                }
            },
            None => {},
        }
        Ok(parser)
    }
}
