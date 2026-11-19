#[macro_export]
macro_rules! insargs_impl {
    (__private__ field $trait:ty, $field_name:literal:$ty:ty) => {
            <$ty as $trait>::arg_desc(stringify!($field_name))
    };
    (__private__ field $trait:ty, $ty:ty) => {
            <$ty as $trait>::arg_desc("")
    };

    (()) => {
        crate::insargs::InsArgs::Big(<() as crate::insargs::BigInsArg>::arg_desc(""))
    };

    (($($field_name:literal:)?$ty:ty)) => {
        crate::insargs::InsArgs::Big(crate::insargs::insargs!(__private__ field crate::insargs::BigInsArg, $($field_name:)?$ty))
    };

    (($($field_name0:literal:)?$ty0:ty, $($field_name1:literal:)?$ty1:ty)) => {
        crate::insargs::InsArgs::Dual(
            crate::insargs::insargs!(__private__ field crate::insargs::InsArg, $($field_name0:)?$ty0),
            crate::insargs::insargs!(__private__ field crate::insargs::InsArg, $($field_name1:)?$ty1)
        )
    };
}
pub use insargs_impl as insargs;
