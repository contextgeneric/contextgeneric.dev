use cgp::core::log::{LogPrimitive, LogValue};

fn is_absent(value: &dyn LogValue) -> bool {
    match value.log_value() {
        LogPrimitive::Str(_)
        | LogPrimitive::U64(_)
        | LogPrimitive::I64(_)
        | LogPrimitive::U128(_)
        | LogPrimitive::I128(_)
        | LogPrimitive::F64(_)
        | LogPrimitive::Bool(_)
        | LogPrimitive::Error(_)
        | LogPrimitive::Display(_)
        | LogPrimitive::Debug(_)
        | LogPrimitive::Any(_) => false,
        LogPrimitive::Absent => true,
    }
}

fn main() {
    is_absent(&1u8);
}
