// Copyright 2026 Quintauris GmbH
// Licensed under the Apache License, Version 2.0 (the "License").
// https://www.apache.org/licenses/LICENSE-2.0

use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{evaluator, loader};

type Vendor = HashMap<String, serde_json::Value>;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum DescriptionContentType {
    #[serde(rename = "text/plain")]
    TextPlain,
    #[serde(rename = "text/markdown")]
    TextMarkdown,
    #[serde(rename = "text/html")]
    TextHtml,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Description {
    pub content_type: Option<DescriptionContentType>,
    pub content: String,
}

impl Description {
    #[allow(unused)]
    pub fn resolve_content_type(&self) -> DescriptionContentType {
        match &self.content_type {
            Some(c) => c.clone(),
            None => DescriptionContentType::TextPlain,
        }
    }
}

#[allow(unused)]
pub trait Described {
    fn resolve_description(&self) -> Option<String>;
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ResetType {
    pub description: Option<Description>,
    pub vendor: Option<Vendor>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ResetAction {
    pub description: Option<Description>,
    pub value: String,
    pub mask: Option<String>,
    pub vendor: Option<Vendor>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Value {
    pub description: Option<Description>,
    pub value: String,
    pub vendor: Option<Vendor>,
}

impl Described for Value {
    fn resolve_description(&self) -> Option<String> {
        match &self.description {
            Some(d) => Some(d.content.clone()),
            None => None,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum FieldAction {
    #[serde(rename = "clear")]
    Clear,
    #[serde(rename = "set")]
    Set,
    #[serde(rename = "toggle")]
    Toggle,
    #[serde(rename = "modify")]
    Modify,
    #[serde(rename = "modify_external")]
    ModifyExternal,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum FieldReadPolicy {
    #[serde(rename = "ignore")]
    Ignore,
    #[serde(rename = "legal")]
    Legal,
    #[serde(rename = "any")]
    Any,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum FieldWritePolicy {
    #[serde(rename = "preserve")]
    Preserve,
    #[serde(rename = "legal")]
    Legal,
    #[serde(rename = "any")]
    Any,
}

type FieldOnRead = Vec<FieldAction>;
type FieldOnWrite = HashMap<String, Vec<FieldAction>>;
type FieldOnReset = ResetAction;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Field {
    pub description: Option<Description>,
    pub position: Option<i32>,
    pub length: Option<u32>,
    pub values: Option<HashMap<String, Value>>,
    pub read_values: Option<HashMap<String, Value>>,
    pub write_values: Option<HashMap<String, Value>>,
    pub ranges: Option<Vec<(String, String)>>,
    pub on_read: Option<FieldOnRead>,
    pub on_write: Option<FieldOnWrite>,
    pub on_reset: Option<FieldOnReset>,
    pub read_policy: Option<FieldReadPolicy>,
    pub write_policy: Option<FieldWritePolicy>,
    pub hw_volatile: Option<bool>,
    pub vendor: Option<Vendor>,
}

impl Described for Field {
    fn resolve_description(&self) -> Option<String> {
        match &self.description {
            Some(d) => Some(d.content.clone()),
            None => None,
        }
    }
}

impl Resolve for Field {}

impl Override for Field {
    fn override_attributes(
        &mut self,
        _: &Option<String>,
        _: &Option<String>,
        _: &Option<Indexing>,
        position: &Option<i32>,
    ) {
        if let Some(p) = position {
            self.position = Some(*p);
        }
    }
}

impl Field {
    #[allow(unused)]
    pub fn resolve_position(
        &self,
        register: &Register,
        addressable: &Addressable,
        peripheral: &Peripheral,
        machine: &Machine,
    ) -> u32 {
        match self.position {
            Some(p) => {
                if p < 0 {
                    let w = register.resolve_width(&addressable, &peripheral, &machine) as i32;

                    (w + p) as u32
                } else {
                    p as u32
                }
            }
            None => 0,
        }
    }

    #[allow(unused)]
    pub fn resolve_length(
        &self,
        register: &Register,
        addressable: &Addressable,
        peripheral: &Peripheral,
        machine: &Machine,
    ) -> u32 {
        let width = register.resolve_width(&addressable, &peripheral, &machine);
        let position = self.resolve_position(register, &addressable, &peripheral, &machine);

        self.length.unwrap_or(width - position)
    }

    #[allow(unused)]
    pub fn resolve_volatility(&self) -> bool {
        return self.hw_volatile.unwrap_or(false);
    }

    #[allow(unused)]
    pub fn resolve_on_read(&self) -> FieldOnRead {
        match &self.on_read {
            Some(o) => o.clone(),
            None => vec![],
        }
    }

    #[allow(unused)]
    pub fn on_write_iter(&self) -> impl Iterator<Item = (Option<usize>, Vec<FieldAction>)> {
        self.on_write
            .iter()
            .flatten()
            .map(|w| (usize::from_str_radix(w.0, 2).ok(), w.1.clone()))
    }

    #[allow(unused)]
    pub fn resolve_read_policy(&self) -> FieldReadPolicy {
        self.read_policy.clone().unwrap_or(FieldReadPolicy::Any)
    }

    #[allow(unused)]
    pub fn resolve_write_policy(&self) -> FieldWritePolicy {
        self.write_policy.clone().unwrap_or(FieldWritePolicy::Any)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IndexingList {
    pub name: String,
    pub start: String,
    pub count: String,
    pub stride: Option<String>,
}

impl IndexingList {
    #[allow(unused)]
    pub fn resolve_stride(&self) -> i64 {
        match &self.stride {
            Some(s) => evaluator::parse_expression(&s),
            None => 1,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IndexingDimensionRange {
    pub lower: String,
    pub upper: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IndexingDimension {
    pub name: String,
    pub stride: Option<String>,
    pub ranges: Vec<IndexingDimensionRange>,
}

impl IndexingDimension {
    #[allow(unused)]
    pub fn resolve_stride(
        &self,
        register: &Register,
        addressable: &Addressable,
        peripheral: &Peripheral,
        machine: &Machine,
    ) -> u32 {
        match &self.stride {
            None => register.resolve_width(&addressable, &peripheral, &machine) / 8,
            Some(x) => evaluator::parse_expression(x.as_str()).try_into().unwrap(),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Indexing {
    pub description: Option<Description>,
    pub dimensions: Vec<IndexingDimension>,
    pub vendor: Option<Vendor>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum RegisterAccessPolicy {
    #[serde(rename = "read_only")]
    ReadOnly,
    #[serde(rename = "write_only")]
    WriteOnly,
    #[serde(rename = "read_write")]
    ReadWrite,
    #[serde(rename = "write_once")]
    WriteOnce,
    #[serde(rename = "read_write_once")]
    ReadWriteOnce,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum RegisterClass {
    #[serde(rename = "memory_mapped")]
    MemoryMapped,
    #[serde(rename = "control_status")]
    ControlStatus,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum Endianness {
    #[serde(rename = "little")]
    Little,
    #[serde(rename = "big")]
    Big,
}

type Overlappings = Vec<Vec<String>>;
type RegisterOnReset = ResetAction;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Register {
    pub description: Option<Description>,
    pub class: Option<RegisterClass>,
    pub offset: Option<String>,
    pub width: Option<u32>,
    pub hw_volatile: Option<bool>,
    pub declarations: Option<HashMap<String, Declaration>>,
    pub values: Option<HashMap<String, Value>>,
    pub fields: Option<HashMap<String, Referenceable<Field>>>,
    pub overlappings: Option<Overlappings>,
    pub access_policy: Option<RegisterAccessPolicy>,
    pub on_reset: Option<RegisterOnReset>,
    pub vendor: Option<Vendor>,
    pub indexing: Option<Indexing>,
}

impl Described for Register {
    fn resolve_description(&self) -> Option<String> {
        match &self.description {
            Some(d) => Some(d.content.clone()),
            None => None,
        }
    }
}

impl Resolve for Register {
    fn resolve(
        &mut self,
        meta_model_search_path: &PathBuf,
        include_search_path: &PathBuf,
    ) -> loader::Result<()> {
        for (_, reference) in &mut self.fields.iter_mut().flatten() {
            reference.resolve(
                &self.declarations,
                meta_model_search_path,
                include_search_path,
            )?;
        }

        Ok(())
    }
}

impl Override for Register {
    fn override_attributes(
        &mut self,
        _: &Option<String>,
        offset: &Option<String>,
        indexing: &Option<Indexing>,
        _: &Option<i32>,
    ) {
        if let Some(o) = offset {
            self.offset = Some(o.clone());
        }

        if let Some(i) = indexing {
            self.indexing = Some(i.clone());
        }
    }
}

impl Register {
    #[allow(unused)]
    pub fn resolve_class(&self, addressable: &Addressable) -> RegisterClass {
        match self.class.as_ref() {
            Some(class) => class.clone(),
            None => addressable.default.register.class.clone(),
        }
    }

    pub fn resolve_width(
        &self,
        addressable: &Addressable,
        peripheral: &Peripheral,
        machine: &Machine,
    ) -> u32 {
        self.width.unwrap_or(
            addressable
                .default
                .register
                .width
                .unwrap_or(peripheral.word_size.unwrap_or(machine.word_size)),
        )
    }

    #[allow(unused)]
    pub fn resolve_volatility(&self, addressable: &Addressable) -> bool {
        let field_volatilities: Vec<bool> = self
            .fields
            .iter()
            .flatten()
            .filter_map(|(_, r)| r.dereference().ok())
            .filter_map(|f| f.hw_volatile)
            .collect();

        if field_volatilities.is_empty() {
            self.hw_volatile
                .unwrap_or(addressable.default.register.hw_volatile.unwrap_or(false))
        } else {
            field_volatilities.iter().any(|x| *x)
        }
    }

    #[allow(unused)]
    pub fn resolve_access_policy(&self, addressable: &Addressable) -> RegisterAccessPolicy {
        self.access_policy.clone().unwrap_or(
            addressable
                .default
                .register
                .access_policy
                .clone()
                .unwrap_or(RegisterAccessPolicy::ReadWrite),
        )
    }
}

pub trait Resolve {
    fn resolve(&mut self, _: &PathBuf, _: &PathBuf) -> loader::Result<()> {
        Ok(())
    }
}

pub trait Override {
    fn override_attributes(
        &mut self,
        base: &Option<String>,
        offset: &Option<String>,
        indexing: &Option<Indexing>,
        position: &Option<i32>,
    );
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum AddressableAttributesAtomicityAmoSupport {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "swap")]
    Swap,
    #[serde(rename = "logical")]
    Logical,
    #[serde(rename = "arithmetic")]
    Arithmetic,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum AddressableAttributesAtomictiyReservability {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "non_eventual")]
    NonEventual,
    #[serde(rename = "eventual")]
    Eventual,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum AddressableAttributesAtomictiyMemoryOrdering {
    #[serde(rename = "main")]
    Main,
    #[serde(rename = "io")]
    Io,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AddressableAttributesAtomicity {
    pub amo_support: Option<AddressableAttributesAtomicityAmoSupport>,
    pub reservability: Option<AddressableAttributesAtomictiyReservability>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AddressableAttributes {
    pub atomicity: Option<AddressableAttributesAtomicity>,
    pub misaligned_atomicity_granule: Option<u32>,
    pub memory_ordering: Option<AddressableAttributesAtomictiyMemoryOrdering>,
    pub coherent: Option<bool>,
    pub cacheable: Option<bool>,
    pub idempotent: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AddressableRegisterDefaults {
    pub class: RegisterClass,
    pub width: Option<u32>,
    pub hw_volatile: Option<bool>,
    pub access_policy: Option<RegisterAccessPolicy>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AddressableDefaults {
    pub register: AddressableRegisterDefaults,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Addressable {
    pub description: Option<Description>,
    pub offset: Option<String>,
    pub size: String,
    pub declarations: Option<HashMap<String, Declaration>>,
    pub registers: Option<HashMap<String, Referenceable<Register>>>,
    pub overlappings: Option<Overlappings>,
    pub read: Option<bool>,
    pub write: Option<bool>,
    pub execute: Option<bool>,
    pub attributes: Option<AddressableAttributes>,
    pub vendor: Option<Vendor>,
    pub indexing: Option<Indexing>,
    pub default: AddressableDefaults,
    pub children: Option<HashMap<String, Addressable>>,
    pub license: Option<String>,
}

impl Described for Addressable {
    fn resolve_description(&self) -> Option<String> {
        match &self.description {
            Some(d) => Some(d.content.clone()),
            None => None,
        }
    }
}

impl Override for Addressable {
    fn override_attributes(
        &mut self,
        _: &Option<String>,
        offset: &Option<String>,
        indexing: &Option<Indexing>,
        _: &Option<i32>,
    ) {
        if let Some(o) = offset {
            self.offset = Some(o.clone());
        }

        if let Some(i) = indexing {
            self.indexing = Some(i.clone());
        }
    }
}

impl Resolve for Addressable {
    fn resolve(
        &mut self,
        meta_model_search_path: &PathBuf,
        include_search_path: &PathBuf,
    ) -> loader::Result<()> {
        for (_, reference) in &mut self.registers.iter_mut().flatten() {
            reference.resolve(
                &self.declarations,
                meta_model_search_path,
                include_search_path,
            )?;
        }

        Ok(())
    }
}

impl Addressable {
    #[allow(unused)]
    pub fn resolve_offset(&self, peripheral: &Peripheral) -> i64 {
        evaluator::parse_expression_option(&peripheral.base)
            + evaluator::parse_expression_option(&self.offset)
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Parameter {
    pub description: Option<Description>,
    pub stage: String,
    pub class: String,
    pub value: Option<String>,
    pub vendor: Option<Vendor>,
}

impl Described for Parameter {
    fn resolve_description(&self) -> Option<String> {
        match &self.description {
            Some(d) => Some(d.content.clone()),
            None => None,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Declaration {
    pub file: Option<String>,
    pub description: Option<Description>,
    pub substitutions: Option<HashMap<String, String>>,
    pub vendor: Option<Vendor>,
    pub peripheral: Option<Peripheral>,
    pub addressable: Option<Addressable>,
    pub register: Option<Peripheral>,
    pub field: Option<Addressable>,
}

impl Described for Declaration {
    fn resolve_description(&self) -> Option<String> {
        match &self.description {
            Some(d) => Some(d.content.clone()),
            None => None,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InstancePeripheral {
    pub base: Option<String>,
    pub indexing: Option<Indexing>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InstanceRegister {
    pub offset: Option<String>,
    pub indexing: Option<Indexing>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InstanceField {
    pub position: Option<i32>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Instance {
    pub instance_of: String,
    pub peripheral: Option<InstancePeripheral>,
    pub register: Option<InstanceRegister>,
    pub field: Option<InstanceField>,
    pub substitutions: Option<HashMap<String, String>>,
    pub vendor: Option<Vendor>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(untagged)]
pub enum Referenceable<T> {
    Reference(Instance),
    Inplace(T),
}

impl<T: Clone + DeserializeOwned + Resolve + Override> Referenceable<T> {
    fn lookup(
        instance: &Instance,
        declarations: &Option<HashMap<String, Declaration>>,
        meta_model_search_path: &PathBuf,
        search_path: &PathBuf,
    ) -> loader::Result<T> {
        let error_unsupported = Err(loader::Error::ValidationError(format!(
            "In-line declarations are not yet supported.",
        )));
        match declarations
            .iter()
            .flatten()
            .find(|(k, _)| **k == instance.instance_of)
        {
            Some((_, import)) => {
                if let Some(file) = &import.file {
                    let mut dependencies: HashSet<PathBuf> = [].into();
                    let mut parameters = match &import.substitutions {
                        Some(s) => s.clone(),
                        None => HashMap::new(),
                    };

                    match &instance.substitutions {
                        Some(s) => {
                            parameters.extend(s.into_iter().map(|(k, v)| (k.clone(), v.clone())));
                        }
                        None => {}
                    }

                    loader::load_model::<T>(
                        &PathBuf::from(&file),
                        meta_model_search_path,
                        search_path,
                        &parameters,
                        &mut dependencies,
                    )
                } else {
                    error_unsupported
                }
            }
            None => Err(loader::Error::ValidationError(format!(
                "Import \"{}\" not found.",
                instance.instance_of
            ))),
        }
    }

    pub fn resolve(
        &mut self,
        declarations: &Option<HashMap<String, Declaration>>,
        meta_model_search_path: &PathBuf,
        include_search_path: &PathBuf,
    ) -> loader::Result<()> {
        match self {
            Referenceable::Reference(reference) => match Referenceable::<T>::lookup(
                reference,
                declarations,
                meta_model_search_path,
                include_search_path,
            ) {
                Ok(mut t) => {
                    if let Some(p) = &reference.peripheral {
                        t.override_attributes(&p.base, &None, &p.indexing, &None);
                    }

                    if let Some(r) = &reference.register {
                        t.override_attributes(&None, &r.offset, &r.indexing, &None);
                    }

                    if let Some(f) = &reference.field {
                        t.override_attributes(&None, &None, &None, &f.position);
                    }

                    *self = Referenceable::<T>::Inplace(t);
                    Ok(())
                }
                Err(e) => Err(e),
            },
            Referenceable::Inplace(_) => Ok(()),
        }
    }

    #[allow(unused)]
    pub fn dereference(&self) -> loader::Result<&T> {
        match self {
            Referenceable::Reference(reference) => Err(loader::Error::ValidationError(
                String::from(format!("Broken reference: {}", reference.instance_of)),
            )),
            Referenceable::Inplace(value) => Ok(value),
        }
    }

    #[allow(unused)]
    pub fn dereference_mut(&mut self) -> loader::Result<&mut T> {
        match self {
            Referenceable::Reference(reference) => Err(loader::Error::ValidationError(
                String::from(format!("Broken reference: {}", reference.instance_of)),
            )),
            Referenceable::Inplace(value) => Ok(value),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum PeripheralArchitectureInstructionSet {
    RV32I,
    RV32E,
    RV64E,
    RV64I,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PeripheralArchitecture {
    pub instruction_set: PeripheralArchitectureInstructionSet,
    pub extensions: Vec<String>,
    pub endianness: Endianness,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Peripheral {
    pub name: String,
    #[serde(skip)]
    pub base: Option<String>,
    pub description: Option<Description>,
    pub instance: Option<String>,
    pub word_size: Option<u32>,
    pub declarations: Option<HashMap<String, Declaration>>,
    pub addressables: HashMap<String, Referenceable<Addressable>>,
    pub overlappings: Option<Overlappings>,
    pub parameters: Option<HashMap<String, Parameter>>,
    pub vendor: Option<Vendor>,
    #[serde(skip)]
    pub indexing: Option<Indexing>,
    pub architecture: Option<PeripheralArchitecture>,
    pub license: Option<String>,
}

impl Described for Peripheral {
    fn resolve_description(&self) -> Option<String> {
        match &self.description {
            Some(d) => Some(d.content.clone()),
            None => None,
        }
    }
}

impl Resolve for Peripheral {
    fn resolve(
        &mut self,
        meta_model_search_path: &PathBuf,
        include_search_path: &PathBuf,
    ) -> loader::Result<()> {
        for (_, reference) in &mut self.addressables {
            reference.resolve(
                &self.declarations,
                meta_model_search_path,
                include_search_path,
            )?;
        }

        Ok(())
    }
}

impl Override for Peripheral {
    fn override_attributes(
        &mut self,
        base: &Option<String>,
        _: &Option<String>,
        indexing: &Option<Indexing>,
        _: &Option<i32>,
    ) {
        if let Some(b) = base {
            self.base = Some(b.clone());
        }

        if let Some(i) = indexing {
            self.indexing = Some(i.clone());
        }
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct MachineOverlappings {
    pub memory_map: Option<Overlappings>,
    pub peripherals: Option<Overlappings>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct MachineMappings {
    pub reset_values: Option<HashMap<String, HashMap<String, ResetAction>>>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Machine {
    pub name: String,
    pub meta_model_version: String,
    pub description: Option<Description>,
    pub word_size: u32,
    pub max_transfer_size: Option<u32>,
    pub declarations: Option<HashMap<String, Declaration>>,
    pub memory_map: HashMap<String, Referenceable<Addressable>>,
    pub peripherals: HashMap<String, Referenceable<Peripheral>>,
    pub overlappings: Option<MachineOverlappings>,
    pub reset_types: Option<HashMap<String, ResetType>>,
    pub mappings: Option<MachineMappings>,
    pub parameters: HashMap<String, Parameter>,
    pub vendor: Option<Vendor>,
    pub license: Option<String>,
}

impl Described for Machine {
    fn resolve_description(&self) -> Option<String> {
        match &self.description {
            Some(d) => Some(d.content.clone()),
            None => None,
        }
    }
}

impl Resolve for Machine {
    fn resolve(
        &mut self,
        meta_model_search_path: &PathBuf,
        include_search_path: &PathBuf,
    ) -> loader::Result<()> {
        for (_, reference) in &mut self.memory_map {
            reference.resolve(
                &self.declarations,
                meta_model_search_path,
                include_search_path,
            )?;
        }

        for (key, reference) in &mut self.peripherals {
            let mut reference_peripheral: Option<InstancePeripheral> = None;

            match reference {
                Referenceable::Reference(r) => reference_peripheral = r.peripheral.clone(),
                Referenceable::Inplace(_) => {}
            }

            match reference_peripheral {
                Some(parameters) => {
                    reference.resolve(
                        &self.declarations,
                        meta_model_search_path,
                        include_search_path,
                    )?;

                    if let Ok(peripheral) = reference.dereference_mut() {
                        peripheral.instance = Some(key.clone());
                        peripheral.base = parameters.base.clone();
                        peripheral.resolve(meta_model_search_path, include_search_path)?;
                    }
                }
                None => {
                    return Err(loader::Error::ValidationError(format!(
                        "Missing reference parameters."
                    )));
                }
            }
        }

        Ok(())
    }
}

impl Machine {
    #[allow(unused)]
    fn resolve_max_transfer_size(&self) -> u32 {
        self.max_transfer_size.unwrap_or(self.word_size)
    }
}

#[cfg(test)]
mod tests {
    use once_cell::sync::Lazy;
    use std::vec;

    use super::*;

    static DESCRIPTION: Description = Description {
        content_type: None,
        content: String::new(),
    };
    static MACHINE: Lazy<Machine> = Lazy::new(|| Machine {
        name: String::new(),
        meta_model_version: String::new(),
        description: None,
        word_size: 128,
        max_transfer_size: None,
        declarations: None,
        memory_map: HashMap::new(),
        peripherals: HashMap::new(),
        overlappings: None,
        reset_types: None,
        mappings: None,
        parameters: HashMap::new(),
        vendor: None,
        license: None,
    });
    static PERIPHERAL: Lazy<Peripheral> = Lazy::new(|| Peripheral {
        name: String::new(),
        description: None,
        instance: Some(String::new()),
        word_size: None,
        base: None,
        declarations: None,
        addressables: HashMap::new(),
        overlappings: None,
        parameters: None,
        vendor: None,
        indexing: None,
        architecture: None,
        license: None,
    });
    static ADDRESSABLE: Addressable = Addressable {
        description: None,
        offset: None,
        size: String::new(),
        declarations: None,
        registers: None,
        overlappings: None,
        read: None,
        write: None,
        execute: None,
        attributes: None,
        vendor: None,
        indexing: None,
        default: AddressableDefaults {
            register: AddressableRegisterDefaults {
                class: RegisterClass::MemoryMapped,
                width: None,
                hw_volatile: Some(false),
                access_policy: Some(RegisterAccessPolicy::ReadOnly),
            },
        },
        children: None,
        license: None,
    };
    static REGISTER: Register = Register {
        description: None,
        class: None,
        offset: None,
        width: None,
        hw_volatile: None,
        declarations: None,
        values: None,
        fields: None,
        overlappings: None,
        access_policy: None,
        on_reset: None,
        indexing: None,
        vendor: None,
    };
    static FIELD: Field = Field {
        description: None,
        position: Some(0),
        length: None,
        hw_volatile: None,
        values: None,
        read_values: None,
        write_values: None,
        ranges: None,
        on_read: None,
        on_write: None,
        on_reset: None,
        read_policy: None,
        write_policy: None,
        vendor: None,
    };

    #[test]
    fn test_description_resolve_content_type() {
        let mut description = DESCRIPTION.clone();

        assert!(matches!(
            description.resolve_content_type(),
            DescriptionContentType::TextPlain
        ));

        description.content_type = Some(DescriptionContentType::TextMarkdown);
        assert!(matches!(
            description.resolve_content_type(),
            DescriptionContentType::TextMarkdown
        ));
    }

    #[test]
    fn test_field_resolve_position() {
        let machine = &MACHINE;
        let peripheral = &PERIPHERAL;
        let addressable = &ADDRESSABLE;
        let register = &REGISTER;
        let mut field = FIELD.clone();

        assert_eq!(
            field.resolve_position(&register, &addressable, &peripheral, &machine),
            0
        );
        field.position = Some(5);
        assert_eq!(
            field.resolve_position(&register, &addressable, &peripheral, &machine),
            5
        );
    }

    #[test]
    fn test_field_resolve_length() {
        let machine = &MACHINE;
        let peripheral = &PERIPHERAL;
        let addressable = &ADDRESSABLE;
        let register = &REGISTER;
        let mut field = FIELD.clone();

        assert_eq!(
            field.resolve_length(&register, &addressable, &peripheral, &machine),
            128
        );
        field.position = Some(16);
        assert_eq!(
            field.resolve_length(&register, &addressable, &peripheral, &machine),
            112
        );
        field.length = Some(8);
        assert_eq!(
            field.resolve_length(&register, &addressable, &peripheral, &machine),
            8
        );
    }

    #[test]
    fn test_field_resolve_volatility() {
        let mut field = FIELD.clone();

        assert_eq!(field.resolve_volatility(), false);

        field.hw_volatile = Some(false);
        assert_eq!(field.resolve_volatility(), false);

        field.hw_volatile = Some(true);
        assert_eq!(field.resolve_volatility(), true);
    }

    #[test]
    fn test_field_resolve_on_read() {
        let mut field = FIELD.clone();

        // No explicit on-read behavior: defaults to no actions.
        assert!(field.resolve_on_read().is_empty());

        field.on_read = Some(vec![FieldAction::Clear]);
        let on_read = field.resolve_on_read();
        assert_eq!(on_read.len(), 1);
        assert!(matches!(on_read[0], FieldAction::Clear));

        // Multiple actions are returned as is, preserving their order.
        field.on_read = Some(vec![FieldAction::Toggle, FieldAction::Modify]);
        let on_read = field.resolve_on_read();
        assert_eq!(on_read.len(), 2);
        assert!(matches!(on_read[0], FieldAction::Toggle));
        assert!(matches!(on_read[1], FieldAction::Modify));
    }

    #[test]
    fn test_field_on_write_iter() {
        let mut field = FIELD.clone();

        // No on-write behavior: nothing to iterate over.
        assert_eq!(field.on_write_iter().count(), 0);

        // Keys are binary strings and are decoded into their numeric value.
        field.on_write = Some(HashMap::from([
            (String::from("1"), vec![FieldAction::Clear]),
            (String::from("10"), vec![FieldAction::Set]),
            (
                String::from("0101"),
                vec![FieldAction::Toggle, FieldAction::ModifyExternal],
            ),
            (String::from("123"), vec![FieldAction::Toggle]),
        ]));

        let mut on_write: Vec<(Option<usize>, Vec<FieldAction>)> = field.on_write_iter().collect();
        // Keys that are not valid binary strings decode to None, which sorts
        // before any Some.
        on_write.sort_by_key(|w| w.0);

        assert_eq!(on_write.len(), 4);
        assert!(matches!(on_write[0], (None, ref a) if matches!(a[..], [FieldAction::Toggle])));
        assert!(matches!(on_write[1], (Some(1), ref a) if matches!(a[..], [FieldAction::Clear])));
        assert!(matches!(on_write[2], (Some(2), ref a) if matches!(a[..], [FieldAction::Set])));
        assert!(matches!(
            on_write[3],
            (Some(5), ref a) if matches!(a[..], [FieldAction::Toggle, FieldAction::ModifyExternal])
        ));
    }

    #[test]
    fn test_field_resolve_read_policy() {
        let mut field = FIELD.clone();

        // No explicit read policy: defaults to any.
        assert!(matches!(field.resolve_read_policy(), FieldReadPolicy::Any));

        // An explicit read policy is returned as is.
        field.read_policy = Some(FieldReadPolicy::Ignore);
        assert!(matches!(
            field.resolve_read_policy(),
            FieldReadPolicy::Ignore
        ));

        field.read_policy = Some(FieldReadPolicy::Legal);
        assert!(matches!(
            field.resolve_read_policy(),
            FieldReadPolicy::Legal
        ));

        field.read_policy = Some(FieldReadPolicy::Any);
        assert!(matches!(field.resolve_read_policy(), FieldReadPolicy::Any));
    }

    #[test]
    fn test_field_resolve_write_policy() {
        let mut field = FIELD.clone();

        // No explicit write policy: defaults to any.
        assert!(matches!(
            field.resolve_write_policy(),
            FieldWritePolicy::Any
        ));

        // An explicit write policy is returned as is.
        field.write_policy = Some(FieldWritePolicy::Preserve);
        assert!(matches!(
            field.resolve_write_policy(),
            FieldWritePolicy::Preserve
        ));

        field.write_policy = Some(FieldWritePolicy::Legal);
        assert!(matches!(
            field.resolve_write_policy(),
            FieldWritePolicy::Legal
        ));

        field.write_policy = Some(FieldWritePolicy::Any);
        assert!(matches!(
            field.resolve_write_policy(),
            FieldWritePolicy::Any
        ));
    }

    #[test]
    fn test_indexing_resolve_stride() {
        let machine = &MACHINE;
        let peripheral = &PERIPHERAL;
        let addressable = &ADDRESSABLE;
        let mut register = REGISTER.clone();

        register.indexing = Some(Indexing {
            description: None,
            dimensions: vec![IndexingDimension {
                name: String::from("dim0"),
                stride: Some(String::from("8")),
                ranges: vec![IndexingDimensionRange {
                    lower: "0".into(),
                    upper: "1".into(),
                }],
            }],
            vendor: None,
        });

        match &register.indexing {
            Some(i) => {
                assert_eq!(
                    i.dimensions[0].resolve_stride(&register, &addressable, &peripheral, &machine),
                    8
                );
            }
            None => unreachable!(),
        }

        register.indexing = Some(Indexing {
            description: None,
            dimensions: vec![IndexingDimension {
                name: String::from("dim0"),
                stride: None,
                ranges: vec![IndexingDimensionRange {
                    lower: "0".into(),
                    upper: "1".into(),
                }],
            }],
            vendor: None,
        });

        match &register.indexing {
            Some(i) => {
                assert_eq!(
                    i.dimensions[0].resolve_stride(&register, &addressable, &peripheral, &machine),
                    16
                );
            }
            None => unreachable!(),
        }
    }

    #[test]
    fn test_indexing_list_resolve_stride() {
        let mut list = IndexingList {
            name: String::from("list0"),
            start: String::from("0"),
            count: String::from("4"),
            stride: None,
        };

        assert_eq!(list.resolve_stride(), 1);

        list.stride = Some(String::from("8"));
        assert_eq!(list.resolve_stride(), 8);

        list.stride = Some(String::from("0x10 * 2"));
        assert_eq!(list.resolve_stride(), 32);
    }

    #[test]
    fn test_machine_resolve_max_transfer_size() {
        let mut machine = Machine {
            name: String::new(),
            meta_model_version: String::new(),
            description: None,
            word_size: 32,
            max_transfer_size: None,
            declarations: None,
            memory_map: HashMap::new(),
            peripherals: HashMap::new(),
            overlappings: None,
            reset_types: None,
            mappings: None,
            parameters: HashMap::new(),
            vendor: None,
            license: None,
        };

        // No explicit maximum transfer size: falls back to the word size.
        assert_eq!(machine.resolve_max_transfer_size(), 32);

        machine.word_size = 64;
        assert_eq!(machine.resolve_max_transfer_size(), 64);

        // Explicit maximum transfer size overrides the word size, whether
        // larger or smaller.
        machine.max_transfer_size = Some(128);
        assert_eq!(machine.resolve_max_transfer_size(), 128);

        machine.max_transfer_size = Some(8);
        assert_eq!(machine.resolve_max_transfer_size(), 8);
    }

    #[test]
    fn test_register_resolve_width() {
        let machine = &MACHINE;
        let mut peripheral = PERIPHERAL.clone();
        let mut addressable = ADDRESSABLE.clone();
        let mut register = REGISTER.clone();

        assert_eq!(
            register.resolve_width(&addressable, &peripheral, &machine),
            128
        );
        peripheral.word_size = Some(64);
        assert_eq!(
            register.resolve_width(&addressable, &peripheral, &machine),
            64
        );
        addressable.default.register.width = Some(32);
        assert_eq!(
            register.resolve_width(&addressable, &peripheral, &machine),
            32
        );
        register.width = Some(16);
        assert_eq!(
            register.resolve_width(&addressable, &peripheral, &machine),
            16
        );
    }

    #[test]
    fn test_register_resolve_class() {
        let mut addressable = ADDRESSABLE.clone();
        let mut register = REGISTER.clone();

        addressable.default.register.class = RegisterClass::ControlStatus;

        register.class = Some(RegisterClass::MemoryMapped);
        assert_eq!(
            register.resolve_class(&addressable),
            RegisterClass::MemoryMapped
        );

        register.class = None;
        assert_eq!(
            register.resolve_class(&addressable),
            RegisterClass::ControlStatus
        );
    }

    #[test]
    fn test_register_resolve_volatility() {
        let mut addressable = ADDRESSABLE.clone();
        let mut register = REGISTER.clone();

        // No fields, no explicit volatility, no addressable default:
        // defaults to non-hw_volatile.
        addressable.default.register.hw_volatile = None;
        assert_eq!(register.resolve_volatility(&addressable), false);

        // No fields, no explicit volatility: falls back to the addressable
        // default.
        addressable.default.register.hw_volatile = Some(true);
        assert_eq!(register.resolve_volatility(&addressable), true);

        addressable.default.register.hw_volatile = Some(false);
        assert_eq!(register.resolve_volatility(&addressable), false);

        // No fields: the register's own volatility overrides the addressable
        // default.
        register.hw_volatile = Some(true);
        assert_eq!(register.resolve_volatility(&addressable), true);

        addressable.default.register.hw_volatile = Some(true);
        register.hw_volatile = Some(false);
        assert_eq!(register.resolve_volatility(&addressable), false);

        // Fields present but none set their own volatility: still falls
        // back to the register's own volatility, then the addressable
        // default.
        let mut field_a = FIELD.clone();
        let mut field_b = FIELD.clone();
        register.fields = Some(HashMap::from([
            (String::from("a"), Referenceable::Inplace(field_a.clone())),
            (String::from("b"), Referenceable::Inplace(field_b.clone())),
        ]));
        assert_eq!(register.resolve_volatility(&addressable), false);

        register.hw_volatile = None;
        assert_eq!(register.resolve_volatility(&addressable), true);

        // At least one field is explicitly non-hw_volatile, but none is
        // hw_volatile: register-level volatility and addressable default are
        // ignored, result is false.
        field_a.hw_volatile = Some(false);
        register.hw_volatile = Some(true);
        register.fields = Some(HashMap::from([
            (String::from("a"), Referenceable::Inplace(field_a.clone())),
            (String::from("b"), Referenceable::Inplace(field_b.clone())),
        ]));
        assert_eq!(register.resolve_volatility(&addressable), false);

        // At least one field is explicitly hw_volatile: register is hw_volatile,
        // regardless of the register's own volatility and addressable
        // default.
        field_b.hw_volatile = Some(true);
        register.hw_volatile = Some(false);
        addressable.default.register.hw_volatile = Some(false);
        register.fields = Some(HashMap::from([
            (String::from("a"), Referenceable::Inplace(field_a.clone())),
            (String::from("b"), Referenceable::Inplace(field_b.clone())),
        ]));
        assert_eq!(register.resolve_volatility(&addressable), true);
    }

    #[test]
    fn test_register_resolve_access_policy() {
        let mut addressable = ADDRESSABLE.clone();
        let mut register = REGISTER.clone();

        // No explicit access policy, no addressable default: defaults to
        // read-write.
        addressable.default.register.access_policy = None;
        assert!(matches!(
            register.resolve_access_policy(&addressable),
            RegisterAccessPolicy::ReadWrite
        ));

        // No explicit access policy: falls back to the addressable default.
        addressable.default.register.access_policy = Some(RegisterAccessPolicy::ReadOnly);
        assert!(matches!(
            register.resolve_access_policy(&addressable),
            RegisterAccessPolicy::ReadOnly
        ));

        addressable.default.register.access_policy = Some(RegisterAccessPolicy::WriteOnce);
        assert!(matches!(
            register.resolve_access_policy(&addressable),
            RegisterAccessPolicy::WriteOnce
        ));

        // An explicit access policy is returned as is, regardless of the
        // addressable default.
        addressable.default.register.access_policy = Some(RegisterAccessPolicy::ReadOnly);

        register.access_policy = Some(RegisterAccessPolicy::WriteOnly);
        assert!(matches!(
            register.resolve_access_policy(&addressable),
            RegisterAccessPolicy::WriteOnly
        ));

        register.access_policy = Some(RegisterAccessPolicy::ReadWrite);
        assert!(matches!(
            register.resolve_access_policy(&addressable),
            RegisterAccessPolicy::ReadWrite
        ));

        register.access_policy = Some(RegisterAccessPolicy::WriteOnce);
        assert!(matches!(
            register.resolve_access_policy(&addressable),
            RegisterAccessPolicy::WriteOnce
        ));

        register.access_policy = Some(RegisterAccessPolicy::ReadWriteOnce);
        assert!(matches!(
            register.resolve_access_policy(&addressable),
            RegisterAccessPolicy::ReadWriteOnce
        ));

        addressable.default.register.access_policy = Some(RegisterAccessPolicy::WriteOnly);
        register.access_policy = Some(RegisterAccessPolicy::ReadOnly);
        assert!(matches!(
            register.resolve_access_policy(&addressable),
            RegisterAccessPolicy::ReadOnly
        ));
    }
}
