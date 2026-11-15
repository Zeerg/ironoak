fn unpack(Parts { body, .. }: Parts) {
    let Response { value, .. } = response();
    let Some(Params { params, .. }) = next() else {
        return;
    };
    match value {
        (mut this @ Self::Bytes(_), Self::Bytes(bytes)) => {
            visit(this, bytes);
        }
        (other @ Self::None, _) => visit(other),
    }
}
