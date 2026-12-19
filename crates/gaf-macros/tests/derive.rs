use gaf_macros::GafType;

#[derive(GafType)]
struct GenericModel<T> {
    name: String,
    value: T,
}

#[test]
fn derive_adds_name_metadata_without_runtime_dependency() {
    let model = GenericModel {
        name: String::new(),
        value: 1_u8,
    };
    let _fields = (&model.name, &model.value);
    assert_eq!(GenericModel::<u8>::GAF_TYPE_NAME, "GenericModel");
    assert_eq!(
        GenericModel::<u8>::GAF_PROPERTIES,
        &[("name", "String"), ("value", "T")]
    );
}
