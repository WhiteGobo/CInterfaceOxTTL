use oxrdf::{GraphNameRef, LiteralRef, NamedNodeRef, TermRef, NamedOrBlankNodeRef, BlankNodeRef, BlankNode, GraphName, NamedOrBlankNode, Term, Literal, NamedNode};
use std::ffi::{c_char, CStr};
use crate::error::GenTermError;



pub trait BNodeMap {
    fn get_bnode(self, key: &str) -> BlankNode;
}

pub fn generate_IdentifiedNode(
    value: *const c_char, value_type: u8,
    map: impl BNodeMap,
    ) -> Result<NamedOrBlankNode, GenTermError>
{
    if value.is_null(){
        return Err(GenTermError::other("IdentifiedNode needs non NULL value"));
    }
    let obj = match unsafe{ CStr::from_ptr(value) }.to_str() {
        Ok(x) => x,
        Err(e) => {return Err(e.into());},
    };
    match value_type {
        0 => {
            match NamedNode::new(obj){
                Ok(x) => Ok(x.into()),
                Err(e) => Err(e.into()),
            }
        },
        1 => Ok(map.get_bnode(obj).into()),
        _ => Err(GenTermError::other("IdentifiedNode must be IRI or BlankNode(0,1)"))
    }
}


fn generate_lang_literal(
    value: *const c_char, value_suffix: *const c_char,
    ) -> Result<Term, GenTermError>
{
    let qq = match transform_n3_to_ox(value){
        Ok(x) => x,
        Err(e) => {return Err(e);},
    };
    let value_ox = match str::from_utf8(qq.as_slice()){
        Ok(x) => x,
        Err(e) => {return Err(e.into());},
    };

    let ret: Term = if value_suffix.is_null(){
        Literal::new_language_tagged_literal_unchecked(value_ox, "").into()
    } else {
        let suf_c = unsafe{ CStr::from_ptr(value_suffix) };
        let suf = match suf_c.to_str() {
            Ok(x) => x,
            Err(e) => {return Err(e.into());},
        };
        Literal::new_language_tagged_literal_unchecked(value_ox, suf).into()
    };
    Ok(ret)
}

fn transform_n3_to_ox(value: *const c_char) -> Result<Vec<u8>, GenTermError> {
    let mut qq: Vec<u8> = Vec::new();
    let val_bytes: &[u8] = match unsafe{ CStr::from_ptr(value) }.to_str() {
        Ok(x) => x.as_bytes(),
        Err(e) => {return Err(e.into());},
    };
    let mut i: usize = 0;
    while let Some(x) = val_bytes.get(i..i+2) {
        qq.push(match x {
            [b'\\', b'\\'] => {i+=1; b'\\'},
            [b'\\', b'n'] => {i+=1; b'\n'},
            [b'\\', b't'] => {i+=1; b'\t'},
            [b'\\', b'\''] => {i+=1; b'\''},
            [b'\\', b'\"'] => {i+=1; b'\"'},
            [a, _] => {*a},
            _ => {break;},
        });
        i += 1;
    }
    if i < val_bytes.len(){
        match val_bytes.last() {
            Some(x) => {qq.push(*x);},
            None => {},
        }
    }
    Ok(qq)
}
fn generate_typed_literal(
    value: *const c_char, value_suffix: *const c_char,
    ) -> Result<Term, GenTermError>
{
    let qq = match transform_n3_to_ox(value){
        Ok(x) => x,
        Err(e) => {return Err(e);},
    };
    let qq2 = match str::from_utf8(qq.as_slice()){
        Ok(x) => x,
        Err(e) => {return Err(e.into());},
    };

    let ret: Term = if value_suffix.is_null(){
        Literal::new_simple_literal(qq2).into()
    } else {
        let suf_c = unsafe{ CStr::from_ptr(value_suffix) };
        let suf_iri = match suf_c.to_str() {
            Ok(suf) => match NamedNodeRef::new(suf) {
                Ok(x) => x,
                Err(e) => {return Err(e.into());},
            },
            Err(e) => {return Err(e.into());},
        };
        Literal::new_typed_literal(qq2, suf_iri).into()
    };
    Ok(ret.into())
}


pub fn generate_Term(
    value: *const c_char, value_suffix: *const c_char,
    value_type: u8,
    map: impl BNodeMap,
    ) -> Result<Term, GenTermError>
{
    if value.is_null(){
        return Err(GenTermError::other("Term needs non NULL value"));
    }
    let obj = match unsafe{ CStr::from_ptr(value) }.to_str() {
        Ok(x) => x,
        Err(e) => {return Err(e.into());},
    };
    match value_type {
        0 => {
            match NamedNode::new(obj){
                Ok(x) => Ok(x.into()),
                Err(e) => Err(e.into()),
            }
        },
        1 => Ok(map.get_bnode(obj).into()),
        2 => generate_typed_literal(value, value_suffix),
        3 => generate_lang_literal(value, value_suffix),
        2 => {
            if value_suffix.is_null(){
                Ok(Literal::new_simple_literal(obj).into())
            } else {
                let suf_c = unsafe{ CStr::from_ptr(value_suffix) };
                let suf_iri = match suf_c.to_str() {
                    Ok(suf) => match NamedNode::new(suf) {
                        Ok(x) => x,
                        Err(e) => {return Err(e.into());},
                    },
                    Err(e) => {return Err(e.into());},
                };
                Ok(Literal::new_typed_literal(obj, suf_iri).into())
            }
        }
        3 => {
            if value_suffix.is_null(){
                Ok(Literal::new_language_tagged_literal_unchecked(obj, "").into())
            } else {
                let suf_c = unsafe{ CStr::from_ptr(value_suffix) };
                let suf = match suf_c.to_str() {
                    Ok(x) => x,
                    Err(e) => {return Err(e.into());},
                };
                Ok(Literal::new_language_tagged_literal_unchecked(obj, suf).into())
            }
        }
        _ => Err(GenTermError::other("Unknown Term type specified (0-3)"))
    }
}


pub fn generate_IRI<'a>(value: *const c_char) -> Result<NamedNodeRef<'a>, GenTermError>
{
    if value.is_null() {
        return Err(GenTermError::other("IRI needs non NULL value"));
    }
    let x: &str = match unsafe {CStr::from_ptr(value)}.to_str(){
        Ok(x) => x,
        Err(e) => {return Err(e.into());},
    };
    match NamedNodeRef::new(x) {
        Ok(x) => Ok(x),
        Err(e) => {return Err(e.into());},
    }
}


pub fn generate_Graph<'a>(
    graph_id: *const c_char, graph_type: u8,
    map: impl BNodeMap,
    ) -> Result<GraphName, ()>
{
    if graph_id.is_null(){
        return Ok(GraphName::DefaultGraph);
    }
    let obj = match unsafe{ CStr::from_ptr(graph_id) }.to_str() {
        Ok(x) => x,
        Err(_) => {return Err(());},
    };
    match graph_type {
        0 => {
            match NamedNodeRef::new(obj){
                Ok(x) => Ok(x.into()),
                Err(_) => Err(()),
            }
        },
        1 => Ok(map.get_bnode(obj).into()),
        _ => Err(())
    }
}
