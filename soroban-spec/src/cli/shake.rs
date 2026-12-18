use std::{collections::HashSet, fs, io::Cursor, path::PathBuf};

use clap::Args;
use stellar_xdr::{Limited, Limits, ReadXdr, ScMetaEntry, ScSpecEntry, WriteXdr};
use wasmparser::{Parser, Payload};

use crate::{
    reduce,
    shaking::{self, Model},
};

const SPEC_SECTION: &str = "contractspecv0";
const META_SECTION: &str = "contractmetav0";

const LIMITS: Limits = Limits {
    depth: 500,
    len: 0x1000000,
};

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("reading {}: {source}", path.display())]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("writing {}: {source}", path.display())]
    Write {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("shaking {}: {source}", path.display())]
    Shake { path: PathBuf, source: ShakeError },
}

#[derive(thiserror::Error, Debug)]
pub enum ShakeError {
    #[error("parsing wasm: {0}")]
    Wasm(#[from] wasmparser::BinaryReaderError),
    #[error("parsing contract spec or meta xdr: {0}")]
    Xdr(#[from] stellar_xdr::Error),
    #[error("reducing contract spec: {0}")]
    Reduce(#[from] reduce::Error),
}

#[derive(Args, Debug, Clone)]
#[command()]
pub struct Cmd {
    /// Contract WASM files to shake in place
    #[arg(required = true)]
    wasm: Vec<PathBuf>,
}

impl Cmd {
    pub fn run(&self) -> Result<(), Error> {
        for path in &self.wasm {
            let wasm = fs::read(path).map_err(|source| Error::Read {
                path: path.clone(),
                source,
            })?;
            let shaken = shake(&wasm).map_err(|source| Error::Shake {
                path: path.clone(),
                source,
            })?;
            if let Some(shaken) = shaken {
                fs::write(path, shaken).map_err(|source| Error::Write {
                    path: path.clone(),
                    source,
                })?;
            }
        }
        Ok(())
    }
}

/// Shakes the spec of a contract WASM by the rules of the model it was built
/// for, removes exact duplicate entries, and, for a WASM shaken by
/// [`Model::References`], reduces the type names.
///
/// Returns the WASM with its spec replaced, or `None` for a WASM that records
/// nothing to shake by.
fn shake(wasm: &[u8]) -> Result<Option<Vec<u8>>, ShakeError> {
    let meta = read_section::<ScMetaEntry>(wasm, META_SECTION)?;
    let model = shaking::model_for_meta(&meta);
    if model == Model::None {
        return Ok(None);
    }

    let spec = read_section::<ScSpecEntry>(wasm, SPEC_SECTION)?;
    let markers = shaking::find_all(wasm);
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    for entry in shaking::filter(spec, &markers, model) {
        if seen.insert(entry.to_xdr(LIMITS)?) {
            entries.push(entry);
        }
    }
    if model == Model::References {
        entries = reduce::reduce(&entries)?.into_entries().collect();
    }

    let mut spec_xdr = Vec::new();
    let mut writer = Limited::new(Cursor::new(&mut spec_xdr), LIMITS);
    for entry in entries {
        entry.write_xdr(&mut writer)?;
    }
    Ok(Some(replace_custom_section(wasm, SPEC_SECTION, &spec_xdr)?))
}

/// Reads the XDR entries of every custom section with the name.
fn read_section<T: ReadXdr>(wasm: &[u8], name: &str) -> Result<Vec<T>, ShakeError> {
    let mut data = Vec::new();
    for payload in Parser::new(0).parse_all(wasm) {
        if let Payload::CustomSection(section) = payload? {
            if section.name() == name {
                data.extend_from_slice(section.data());
            }
        }
    }
    Ok(T::read_xdr_iter(&mut Limited::new(Cursor::new(data), LIMITS)).collect::<Result<_, _>>()?)
}

/// Copies the WASM without the custom sections with the name, and appends one
/// custom section with the name and the content.
fn replace_custom_section(
    wasm: &[u8],
    name: &str,
    content: &[u8],
) -> Result<Vec<u8>, wasmparser::BinaryReaderError> {
    // The magic and version.
    let mut out = wasm[..8].to_vec();
    for payload in Parser::new(0).parse_all(wasm) {
        let payload = payload?;
        if matches!(&payload, Payload::CustomSection(section) if section.name() == name) {
            continue;
        }
        if let Some((id, range)) = payload.as_section() {
            out.push(id);
            write_leb128(&mut out, range.len());
            out.extend_from_slice(&wasm[range]);
        }
    }
    let mut section = Vec::new();
    write_leb128(&mut section, name.len());
    section.extend_from_slice(name.as_bytes());
    section.extend_from_slice(content);
    out.push(0);
    write_leb128(&mut out, section.len());
    out.extend_from_slice(&section);
    Ok(out)
}

fn write_leb128(out: &mut Vec<u8>, mut value: usize) {
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        if value == 0 {
            out.push(byte);
            return;
        }
        out.push(byte | 0x80);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read;
    use stellar_xdr::{
        ScMetaV0, ScSpecFunctionInputV0, ScSpecFunctionV0, ScSpecTypeDef, ScSpecTypeUdt,
        ScSpecUdtEnumCaseV0, ScSpecUdtEnumV0, StringM, VecM,
    };

    fn function(name: &str, input: &str) -> ScSpecEntry {
        ScSpecEntry::FunctionV0(ScSpecFunctionV0 {
            doc: StringM::default(),
            name: name.try_into().unwrap(),
            inputs: vec![ScSpecFunctionInputV0 {
                doc: StringM::default(),
                name: "arg".try_into().unwrap(),
                type_: ScSpecTypeDef::Udt(ScSpecTypeUdt {
                    name: input.try_into().unwrap(),
                }),
            }]
            .try_into()
            .unwrap(),
            outputs: VecM::default(),
        })
    }

    fn enum_(name: &str) -> ScSpecEntry {
        ScSpecEntry::UdtEnumV0(ScSpecUdtEnumV0 {
            doc: StringM::default(),
            lib: StringM::default(),
            name: name.try_into().unwrap(),
            cases: vec![ScSpecUdtEnumCaseV0 {
                doc: StringM::default(),
                name: "Variant".try_into().unwrap(),
                value: 0,
            }]
            .try_into()
            .unwrap(),
        })
    }

    /// A WASM with only a meta section recording the SDK version, and a spec
    /// section with the entries.
    fn wasm(sdk_version: &str, spec: &[ScSpecEntry]) -> Vec<u8> {
        let meta = ScMetaEntry::ScMetaV0(ScMetaV0 {
            key: shaking::SDK_VERSION_META_KEY.try_into().unwrap(),
            val: sdk_version.try_into().unwrap(),
        })
        .to_xdr(LIMITS)
        .unwrap();
        let spec: Vec<u8> = spec
            .iter()
            .flat_map(|entry| entry.to_xdr(LIMITS).unwrap())
            .collect();
        let wasm = b"\0asm\x01\0\0\0";
        let wasm = replace_custom_section(wasm, META_SECTION, &meta).unwrap();
        replace_custom_section(&wasm, SPEC_SECTION, &spec).unwrap()
    }

    #[test]
    fn shakes_dedups_and_reduces() {
        let wasm = wasm(
            "30.0.0",
            &[
                function("f", "::a::Used"),
                enum_("::a::Used"),
                enum_("::a::Used"),
                enum_("::a::Unused"),
            ],
        );
        let shaken = shake(&wasm).unwrap().unwrap();
        assert_eq!(
            read::from_wasm(&shaken).unwrap(),
            [function("f", "Used"), enum_("Used")],
        );
        // The other sections are unchanged.
        assert_eq!(
            read_section::<ScMetaEntry>(&shaken, META_SECTION).unwrap(),
            read_section::<ScMetaEntry>(&wasm, META_SECTION).unwrap(),
        );
    }

    #[test]
    fn leaves_wasm_with_no_model() {
        let wasm = wasm("29.0.0", &[function("f", "Used"), enum_("Unused")]);
        assert!(shake(&wasm).unwrap().is_none());
    }
}
