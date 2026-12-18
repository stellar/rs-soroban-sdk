use crate::{
    self as soroban_sdk, contract, contractevent, contracttype, map, symbol_short,
    testutils::Events as _, vec, xdr, Env, Event, IntoVal, Map, String, Symbol, TryFromVal, Val,
    Vec,
};

#[test]
fn test_defaults() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());

    #[contractevent]
    pub struct MyEvent {
        #[topic]
        name: Symbol,
        value: Symbol,
    }

    let event = MyEvent {
        name: symbol_short!("hi"),
        value: symbol_short!("hello"),
    };
    env.as_contract(&id, || {
        event.publish(&env);
    });

    let data: Val = map![
        &env,
        (
            symbol_short!("value"),
            <_ as IntoVal<Env, Val>>::into_val(&symbol_short!("hello"), &env),
        ),
    ]
    .into_val(&env);
    let expected_event = xdr::ContractEvent {
        ext: xdr::ExtensionPoint::V0,
        type_: xdr::ContractEventType::Contract,
        contract_id: Some(id.contract_id()),
        body: xdr::ContractEventBody::V0(xdr::ContractEventV0 {
            topics: vec![&env, symbol_short!("my_event"), symbol_short!("hi")].into(),
            data: xdr::ScVal::try_from_val(&env, &data).unwrap(),
        }),
    };
    assert_eq!(env.events().all(), std::vec![expected_event.clone()]);
    assert_eq!(event.to_xdr(&env, &id), expected_event);
}

#[test]
fn test_prefix_topics() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());

    #[contractevent(topics = ["topic1", "topic2"])]
    pub struct MyEvent {
        #[topic]
        name: Symbol,
        value: Symbol,
    }

    let event = MyEvent {
        name: symbol_short!("hi"),
        value: symbol_short!("hello"),
    };
    env.as_contract(&id, || {
        event.publish(&env);
    });

    let data: Val = map![
        &env,
        (
            symbol_short!("value"),
            <_ as IntoVal<Env, Val>>::into_val(&symbol_short!("hello"), &env),
        ),
    ]
    .into_val(&env);
    let expected_event = xdr::ContractEvent {
        ext: xdr::ExtensionPoint::V0,
        type_: xdr::ContractEventType::Contract,
        contract_id: Some(id.contract_id()),
        body: xdr::ContractEventBody::V0(xdr::ContractEventV0 {
            topics: vec![
                &env,
                symbol_short!("topic1"),
                symbol_short!("topic2"),
                symbol_short!("hi"),
            ]
            .into(),
            data: xdr::ScVal::try_from_val(&env, &data).unwrap(),
        }),
    };
    assert_eq!(env.events().all(), std::vec![expected_event.clone()],);
    assert_eq!(event.to_xdr(&env, &id), expected_event);
}

#[test]
fn test_no_prefix_topics() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());

    #[contractevent(topics = [])]
    pub struct MyEvent {
        #[topic]
        name: Symbol,
        value: Symbol,
    }

    let event = MyEvent {
        name: symbol_short!("hi"),
        value: symbol_short!("hello"),
    };
    env.as_contract(&id, || {
        event.publish(&env);
    });

    let data: Val = map![
        &env,
        (
            symbol_short!("value"),
            <_ as IntoVal<Env, Val>>::into_val(&symbol_short!("hello"), &env),
        ),
    ]
    .into_val(&env);
    let expected_event = xdr::ContractEvent {
        ext: xdr::ExtensionPoint::V0,
        type_: xdr::ContractEventType::Contract,
        contract_id: Some(id.contract_id()),
        body: xdr::ContractEventBody::V0(xdr::ContractEventV0 {
            topics: vec![&env, symbol_short!("hi")].into(),
            data: xdr::ScVal::try_from_val(&env, &data).unwrap(),
        }),
    };
    assert_eq!(env.events().all(), std::vec![expected_event.clone()],);
    assert_eq!(event.to_xdr(&env, &id), expected_event);
}

#[test]
fn test_no_topics() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());

    #[contractevent(topics = [])]
    pub struct MyEvent {
        value: Symbol,
    }

    let event = MyEvent {
        value: symbol_short!("hello"),
    };
    env.as_contract(&id, || {
        event.publish(&env);
    });

    let data: Val = map![
        &env,
        (
            symbol_short!("value"),
            <_ as IntoVal<Env, Val>>::into_val(&symbol_short!("hello"), &env),
        ),
    ]
    .into_val(&env);
    let expected_event = xdr::ContractEvent {
        ext: xdr::ExtensionPoint::V0,
        type_: xdr::ContractEventType::Contract,
        contract_id: Some(id.contract_id()),
        body: xdr::ContractEventBody::V0(xdr::ContractEventV0 {
            topics: Vec::<Val>::new(&env).into(),
            data: xdr::ScVal::try_from_val(&env, &data).unwrap(),
        }),
    };
    assert_eq!(env.events().all(), std::vec![expected_event.clone()],);
    assert_eq!(event.to_xdr(&env, &id), expected_event);
}

#[test]
fn test_no_topics_no_data() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());

    #[contractevent(topics = [])]
    pub struct MyEvent {}

    let event = MyEvent {};
    env.as_contract(&id, || {
        event.publish(&env);
    });

    let data: Val = Map::<Symbol, Val>::new(&env).into_val(&env);
    let expected_event = xdr::ContractEvent {
        ext: xdr::ExtensionPoint::V0,
        type_: xdr::ContractEventType::Contract,
        contract_id: Some(id.contract_id()),
        body: xdr::ContractEventBody::V0(xdr::ContractEventV0 {
            topics: Vec::<Val>::new(&env).into(),
            data: xdr::ScVal::try_from_val(&env, &data).unwrap(),
        }),
    };
    assert_eq!(env.events().all(), std::vec![expected_event.clone()],);
    assert_eq!(event.to_xdr(&env, &id), expected_event);
}

#[test]
fn test_topic_attr_as_raw_ident() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());

    #[contractevent]
    pub struct MyEvent {
        #[r#topic]
        name: Symbol,
        value: Symbol,
    }

    env.as_contract(&id, || {
        MyEvent {
            name: symbol_short!("hi"),
            value: symbol_short!("hello"),
        }
        .publish(&env);
    });

    // Assert that the 'name' field is included in the topic list, not the data.
    assert_eq!(
        env.events().all(),
        vec![
            &env,
            (
                id,
                (symbol_short!("my_event"), symbol_short!("hi")).into_val(&env),
                map![&env, (symbol_short!("value"), symbol_short!("hello"))].into_val(&env),
            ),
        ]
    );
}

#[test]
fn test_unit_struct() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());

    #[contractevent]
    pub struct MyEvent;

    let event = MyEvent;
    env.as_contract(&id, || {
        event.publish(&env);
    });

    let data: Val = Map::<Symbol, Val>::new(&env).into_val(&env);
    let expected_event = xdr::ContractEvent {
        ext: xdr::ExtensionPoint::V0,
        type_: xdr::ContractEventType::Contract,
        contract_id: Some(id.contract_id()),
        body: xdr::ContractEventBody::V0(xdr::ContractEventV0 {
            topics: vec![&env, symbol_short!("my_event")].into(),
            data: xdr::ScVal::try_from_val(&env, &data).unwrap(),
        }),
    };
    assert_eq!(env.events().all(), std::vec![expected_event.clone()]);
    assert_eq!(event.to_xdr(&env, &id), expected_event);
}

#[test]
fn test_data_single_value() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());

    #[contractevent(data_format = "single-value")]
    pub struct MyEvent {
        #[topic]
        name: Symbol,
        value: Symbol,
    }

    let event = MyEvent {
        name: symbol_short!("hi"),
        value: symbol_short!("yo"),
    };
    env.as_contract(&id, || {
        event.publish(&env);
    });

    let data: Val = symbol_short!("yo").into_val(&env);
    let expected_event = xdr::ContractEvent {
        ext: xdr::ExtensionPoint::V0,
        type_: xdr::ContractEventType::Contract,
        contract_id: Some(id.contract_id()),
        body: xdr::ContractEventBody::V0(xdr::ContractEventV0 {
            topics: vec![&env, symbol_short!("my_event"), symbol_short!("hi")].into(),
            data: xdr::ScVal::try_from_val(&env, &data).unwrap(),
        }),
    };
    assert_eq!(env.events().all(), std::vec![expected_event.clone()],);
    assert_eq!(event.to_xdr(&env, &id), expected_event);
}

#[test]
fn test_data_single_value_no_data() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());

    #[contractevent(data_format = "single-value")]
    pub struct MyEvent {
        #[topic]
        name: Symbol,
    }

    let event = MyEvent {
        name: symbol_short!("hi"),
    };
    env.as_contract(&id, || {
        event.publish(&env);
    });

    let data: Val = ().into_val(&env);
    let expected_event = xdr::ContractEvent {
        ext: xdr::ExtensionPoint::V0,
        type_: xdr::ContractEventType::Contract,
        contract_id: Some(id.contract_id()),
        body: xdr::ContractEventBody::V0(xdr::ContractEventV0 {
            topics: vec![&env, symbol_short!("my_event"), symbol_short!("hi")].into(),
            data: xdr::ScVal::try_from_val(&env, &data).unwrap(),
        }),
    };
    assert_eq!(env.events().all(), std::vec![expected_event.clone()],);
    assert_eq!(event.to_xdr(&env, &id), expected_event);
}

#[test]
fn test_data_vec() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());

    #[contracttype]
    pub struct MyType1 {
        value: u32,
    }

    #[contracttype]
    pub struct MyType2(u32);

    #[contracttype]
    pub enum MyType3 {
        Value(u32),
    }

    #[contracttype]
    pub enum MyType4 {
        Value = 4,
    }

    #[contractevent(data_format = "vec")]
    pub struct MyEvent {
        #[topic]
        name: Symbol,
        value: Symbol,
        value2: u32,
        value3: Vec<u32>,
        value4: String,
        value5: MyType1,
        value6: MyType2,
        value7: MyType3,
        value8: MyType4,
    }

    let event = MyEvent {
        name: symbol_short!("hi"),
        value: symbol_short!("yo"),
        value2: 2,
        value3: Vec::new(&env),
        value4: String::from_str(&env, "asdf"),
        value5: MyType1 { value: 1 },
        value6: MyType2(2),
        value7: MyType3::Value(3),
        value8: MyType4::Value,
    };
    env.as_contract(&id, || {
        event.publish(&env);
    });

    let data: Val = (
        symbol_short!("yo"),
        2u32,
        Vec::<u32>::new(&env),
        String::from_str(&env, "asdf"),
        MyType1 { value: 1 },
        MyType2(2),
        MyType3::Value(3),
        MyType4::Value,
    )
        .into_val(&env);
    let expected_event = xdr::ContractEvent {
        ext: xdr::ExtensionPoint::V0,
        type_: xdr::ContractEventType::Contract,
        contract_id: Some(id.contract_id()),
        body: xdr::ContractEventBody::V0(xdr::ContractEventV0 {
            topics: vec![&env, symbol_short!("my_event"), symbol_short!("hi")].into(),
            data: xdr::ScVal::try_from_val(&env, &data).unwrap(),
        }),
    };
    assert_eq!(env.events().all(), std::vec![expected_event.clone()],);
    assert_eq!(event.to_xdr(&env, &id), expected_event);
}

#[test]
fn test_data_vec_no_data() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());

    #[contractevent(data_format = "vec")]
    pub struct MyEvent {
        #[topic]
        name: Symbol,
    }

    let event = MyEvent {
        name: symbol_short!("hi"),
    };
    env.as_contract(&id, || {
        event.publish(&env);
    });

    let data: Val = Vec::<Val>::new(&env).into_val(&env);
    let expected_event = xdr::ContractEvent {
        ext: xdr::ExtensionPoint::V0,
        type_: xdr::ContractEventType::Contract,
        contract_id: Some(id.contract_id()),
        body: xdr::ContractEventBody::V0(xdr::ContractEventV0 {
            topics: vec![&env, symbol_short!("my_event"), symbol_short!("hi")].into(),
            data: xdr::ScVal::try_from_val(&env, &data).unwrap(),
        }),
    };
    assert_eq!(env.events().all(), std::vec![expected_event.clone()],);
    assert_eq!(event.to_xdr(&env, &id), expected_event);
}

#[test]
fn test_data_vec_preserves_field_order() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());

    // Fields are named so that alphabetical order differs from declaration order
    #[contractevent(data_format = "vec")]
    pub struct Deposit {
        #[topic]
        addr: Symbol,
        time: u64,
        amount: i128,
    }

    let event = Deposit {
        addr: symbol_short!("user"),
        time: 1000u64,
        amount: 500i128,
    };
    env.as_contract(&id, || {
        event.publish(&env);
    });

    let data: Val = (1000u64, 500i128).into_val(&env);
    let expected_event = xdr::ContractEvent {
        ext: xdr::ExtensionPoint::V0,
        type_: xdr::ContractEventType::Contract,
        contract_id: Some(id.contract_id()),
        body: xdr::ContractEventBody::V0(xdr::ContractEventV0 {
            topics: vec![&env, symbol_short!("deposit"), symbol_short!("user")].into(),
            data: xdr::ScVal::try_from_val(&env, &data).unwrap(),
        }),
    };
    assert_eq!(env.events().all(), std::vec![expected_event.clone()],);
    assert_eq!(event.to_xdr(&env, &id), expected_event);
}

#[test]
fn test_data_map() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());

    #[contractevent(data_format = "map")]
    pub struct MyEvent {
        #[topic]
        name: Symbol,
        value: Symbol,
        value2: u32,
    }

    let event = MyEvent {
        name: symbol_short!("hi"),
        value: symbol_short!("yo"),
        value2: 2,
    };
    env.as_contract(&id, || {
        event.publish(&env);
    });

    let data: Val = map![
        &env,
        (
            symbol_short!("value"),
            <_ as IntoVal<Env, Val>>::into_val(&symbol_short!("yo"), &env),
        ),
        (
            symbol_short!("value2"),
            <_ as IntoVal<Env, Val>>::into_val(&2u32, &env),
        ),
    ]
    .into_val(&env);
    let expected_event = xdr::ContractEvent {
        ext: xdr::ExtensionPoint::V0,
        type_: xdr::ContractEventType::Contract,
        contract_id: Some(id.contract_id()),
        body: xdr::ContractEventBody::V0(xdr::ContractEventV0 {
            topics: vec![&env, symbol_short!("my_event"), symbol_short!("hi")].into(),
            data: xdr::ScVal::try_from_val(&env, &data).unwrap(),
        }),
    };
    assert_eq!(env.events().all(), std::vec![expected_event.clone()],);
    assert_eq!(event.to_xdr(&env, &id), expected_event);
}

#[test]
fn test_data_map_none_fields_omitted() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());

    #[contractevent(data_format = "map")]
    pub struct MyEvent {
        #[topic]
        name: Symbol,
        value: Symbol,
        value2: Option<u32>,
    }

    let event = MyEvent {
        name: symbol_short!("hi"),
        value: symbol_short!("yo"),
        value2: None,
    };
    env.as_contract(&id, || {
        event.publish(&env);
    });

    // Fields that are void, which an Option field that is None is, are omitted
    // from the map.
    let data: Val = map![
        &env,
        (
            symbol_short!("value"),
            <_ as IntoVal<Env, Val>>::into_val(&symbol_short!("yo"), &env),
        ),
    ]
    .into_val(&env);
    let expected_event = xdr::ContractEvent {
        ext: xdr::ExtensionPoint::V0,
        type_: xdr::ContractEventType::Contract,
        contract_id: Some(id.contract_id()),
        body: xdr::ContractEventBody::V0(xdr::ContractEventV0 {
            topics: vec![&env, symbol_short!("my_event"), symbol_short!("hi")].into(),
            data: xdr::ScVal::try_from_val(&env, &data).unwrap(),
        }),
    };
    assert_eq!(env.events().all(), std::vec![expected_event.clone()],);
    assert_eq!(event.to_xdr(&env, &id), expected_event);
}

#[test]
fn test_data_map_not_sparse_none_fields_written() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());

    #[contractevent(data_format = "map", sparse = false)]
    pub struct MyEvent {
        #[topic]
        name: Symbol,
        value: Symbol,
        value2: Option<u32>,
    }

    let event = MyEvent {
        name: symbol_short!("hi"),
        value: symbol_short!("yo"),
        value2: None,
    };
    env.as_contract(&id, || {
        event.publish(&env);
    });

    // With sparse = false every field is written to the map, including the
    // fields that are void, which an Option field that is None is.
    let data: Val = map![
        &env,
        (
            symbol_short!("value"),
            <_ as IntoVal<Env, Val>>::into_val(&symbol_short!("yo"), &env),
        ),
        (symbol_short!("value2"), Val::VOID.to_val()),
    ]
    .into_val(&env);
    let expected_event = xdr::ContractEvent {
        ext: xdr::ExtensionPoint::V0,
        type_: xdr::ContractEventType::Contract,
        contract_id: Some(id.contract_id()),
        body: xdr::ContractEventBody::V0(xdr::ContractEventV0 {
            topics: vec![&env, symbol_short!("my_event"), symbol_short!("hi")].into(),
            data: xdr::ScVal::try_from_val(&env, &data).unwrap(),
        }),
    };
    assert_eq!(env.events().all(), std::vec![expected_event.clone()],);
    assert_eq!(event.to_xdr(&env, &id), expected_event);
}

#[test]
fn test_data_map_none_nested_in_contracttype_not_omitted() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());

    #[contracttype]
    #[derive(Debug, Eq, PartialEq)]
    pub struct Detail {
        pub note: Option<u32>,
    }

    #[contractevent(data_format = "map")]
    pub struct MyEvent {
        #[topic]
        name: Symbol,
        value2: Option<u32>,
        detail: Detail,
    }

    let event = MyEvent {
        name: symbol_short!("hi"),
        value2: None,
        detail: Detail { note: None },
    };
    env.as_contract(&id, || {
        event.publish(&env);
    });

    // Only the event's own map is packed sparsely. The value2 field of the event
    // is None, and so is omitted, but the note field of the Detail struct is
    // packed by contracttype, which writes every field, and so is present with a
    // void value.
    let detail: Val = map![&env, (symbol_short!("note"), Val::VOID.to_val())].into_val(&env);
    let data: Val = map![&env, (symbol_short!("detail"), detail)].into_val(&env);
    let expected_event = xdr::ContractEvent {
        ext: xdr::ExtensionPoint::V0,
        type_: xdr::ContractEventType::Contract,
        contract_id: Some(id.contract_id()),
        body: xdr::ContractEventBody::V0(xdr::ContractEventV0 {
            topics: vec![&env, symbol_short!("my_event"), symbol_short!("hi")].into(),
            data: xdr::ScVal::try_from_val(&env, &data).unwrap(),
        }),
    };
    assert_eq!(env.events().all(), std::vec![expected_event.clone()],);
    assert_eq!(event.to_xdr(&env, &id), expected_event);
}

#[test]
fn test_data_map_no_data() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());

    #[contractevent(data_format = "map")]
    pub struct MyEvent {
        #[topic]
        name: Symbol,
    }

    let event = MyEvent {
        name: symbol_short!("hi"),
    };
    env.as_contract(&id, || {
        event.publish(&env);
    });

    let data: Val = Map::<Symbol, Val>::new(&env).into_val(&env);
    let expected_event = xdr::ContractEvent {
        ext: xdr::ExtensionPoint::V0,
        type_: xdr::ContractEventType::Contract,
        contract_id: Some(id.contract_id()),
        body: xdr::ContractEventBody::V0(xdr::ContractEventV0 {
            topics: vec![&env, symbol_short!("my_event"), symbol_short!("hi")].into(),
            data: xdr::ScVal::try_from_val(&env, &data).unwrap(),
        }),
    };
    assert_eq!(env.events().all(), std::vec![expected_event.clone()],);
    assert_eq!(event.to_xdr(&env, &id), expected_event);
}

#[test]
fn test_data_map_sorts_fields() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());

    #[contractevent(data_format = "map")]
    pub struct Deposit {
        #[topic]
        addr: Symbol,
        time: u64,
        amount: i128,
    }

    let event = Deposit {
        addr: symbol_short!("user"),
        time: 1000u64,
        amount: 500i128,
    };
    env.as_contract(&id, || {
        event.publish(&env);
    });

    let data: Val = map![
        &env,
        (
            symbol_short!("amount"),
            <_ as IntoVal<Env, Val>>::into_val(&500i128, &env),
        ),
        (
            symbol_short!("time"),
            <_ as IntoVal<Env, Val>>::into_val(&1000u64, &env),
        ),
    ]
    .into_val(&env);
    let expected_event = xdr::ContractEvent {
        ext: xdr::ExtensionPoint::V0,
        type_: xdr::ContractEventType::Contract,
        contract_id: Some(id.contract_id()),
        body: xdr::ContractEventBody::V0(xdr::ContractEventV0 {
            topics: vec![&env, symbol_short!("deposit"), symbol_short!("user")].into(),
            data: xdr::ScVal::try_from_val(&env, &data).unwrap(),
        }),
    };
    assert_eq!(env.events().all(), std::vec![expected_event.clone()],);
    assert_eq!(event.to_xdr(&env, &id), expected_event);
}

#[test]
fn test_ref_fields() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());

    #[contractevent]
    pub struct MyEvent<'a> {
        #[topic]
        name: &'a Symbol,
        value: &'a Symbol,
        value2: u32,
    }

    let event = MyEvent {
        name: &symbol_short!("hi"),
        value: &symbol_short!("yo"),
        value2: 2,
    };
    env.as_contract(&id, || {
        event.publish(&env);
    });

    let data: Val = map![
        &env,
        (
            symbol_short!("value"),
            <_ as IntoVal<Env, Val>>::into_val(&symbol_short!("yo"), &env),
        ),
        (
            symbol_short!("value2"),
            <_ as IntoVal<Env, Val>>::into_val(&2u32, &env),
        ),
    ]
    .into_val(&env);
    let expected_event = xdr::ContractEvent {
        ext: xdr::ExtensionPoint::V0,
        type_: xdr::ContractEventType::Contract,
        contract_id: Some(id.contract_id()),
        body: xdr::ContractEventBody::V0(xdr::ContractEventV0 {
            topics: vec![&env, symbol_short!("my_event"), symbol_short!("hi")].into(),
            data: xdr::ScVal::try_from_val(&env, &data).unwrap(),
        }),
    };
    assert_eq!(env.events().all(), std::vec![expected_event.clone()],);
    assert_eq!(event.to_xdr(&env, &id), expected_event);
}

#[test]
fn test_event_comparison_tuple_vec() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());

    #[contractevent]
    pub struct MyEvent {
        #[topic]
        name: Symbol,
        value: Symbol,
    }

    let event = MyEvent {
        name: symbol_short!("hi"),
        value: Symbol::new(&env, "i_am_too_long_for_symbol_short"),
    };
    let event_2 = MyEvent {
        name: symbol_short!("hi"),
        value: symbol_short!("hello"),
    };
    env.as_contract(&id, || {
        event.publish(&env);
        event_2.publish(&env);
    });

    assert_ne!(
        env.events().all(),
        vec![
            &env,
            (id.clone(), event.topics(&env), event.data(&env)),
            (id.clone(), event_2.topics(&env), event.data(&env)),
        ]
    );
    assert_eq!(
        env.events().all(),
        vec![
            &env,
            (id.clone(), event.topics(&env), event.data(&env)),
            (id.clone(), event_2.topics(&env), event_2.data(&env)),
        ]
    );
}

#[test]
fn test_events_for_diff_contracts() {
    let env = Env::default();

    #[contract]
    pub struct Contract;
    let id = env.register(Contract, ());
    let id_2 = env.register(Contract, ());

    #[contractevent]
    pub struct MyEvent {
        #[topic]
        name: Symbol,
        amount: i128,
    }

    let pub_event_1 = MyEvent {
        name: symbol_short!("hello"),
        amount: 42,
    };
    let pub_event_2 = MyEvent {
        name: symbol_short!("world"),
        amount: 0,
    };
    let pub_event_3 = MyEvent {
        name: symbol_short!("farewell"),
        amount: -1,
    };

    env.as_contract(&id, || {
        pub_event_1.publish(&env);
        env.as_contract(&id_2, || {
            pub_event_2.publish(&env);
        });
        pub_event_3.publish(&env);
    });

    assert_eq!(
        env.events().all().filter_by_contract(&id),
        std::vec![pub_event_1.to_xdr(&env, &id), pub_event_3.to_xdr(&env, &id),],
    );
    assert_eq!(
        env.events().all().filter_by_contract(&id_2),
        std::vec![pub_event_2.to_xdr(&env, &id_2),],
    );
}
