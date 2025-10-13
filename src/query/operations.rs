use std::fmt;

/// Represents a jq operation/filter
#[derive(Debug, Clone, PartialEq)]
pub enum Operation {
    /// Identity filter (.)
    Identity,

    /// Field access (.field)
    Field(String),

    /// Array iterator (.[])
    ArrayIterator,

    /// Array index access (.[n])
    ArrayIndex(usize),

    /// Array slice (.[n:m])
    ArraySlice(Option<usize>, Option<usize>),

    /// Select filter (select(condition))
    Select(String),

    /// Map operation (map(expr))
    Map(String),

    /// Sort
    Sort,

    /// Sort by field (sort_by(.field))
    SortBy(String),

    /// Group by field (group_by(.field))
    GroupBy(String),

    /// Unique
    Unique,

    /// Unique by field (unique_by(.field))
    UniqueBy(String),

    /// Reverse
    Reverse,

    /// Keys
    Keys,

    /// Values
    Values,

    /// Length
    Length,

    /// Type
    Type,

    /// Has key (has("key"))
    Has(String),

    /// Contains (contains(value))
    Contains(String),

    /// Starts with (startswith("value"))
    StartsWith(String),

    /// Ends with (endswith("value"))
    EndsWith(String),

    /// Add (sum of array elements)
    Add,

    /// Min
    Min,

    /// Max
    Max,

    /// First element (first)
    First,

    /// Last element (last)
    Last,

    /// Flatten array (flatten)
    Flatten,

    /// Flatten with depth (flatten(n))
    FlattenDepth(usize),

    /// To entries (to_entries)
    ToEntries,

    /// From entries (from_entries)
    FromEntries,

    /// Split string (split("delimiter"))
    Split(String),

    /// Join array (join("separator"))
    Join(String),

    /// Custom raw jq expression
    Raw(String),
}

impl Operation {
    /// Get a human-readable description of the operation
    pub fn description(&self) -> &'static str {
        match self {
            Operation::Identity => "Root object",
            Operation::Field(_) => "Access field",
            Operation::ArrayIterator => "Iterate array elements",
            Operation::ArrayIndex(_) => "Access array index",
            Operation::ArraySlice(_, _) => "Slice array",
            Operation::Select(_) => "Filter by condition",
            Operation::Map(_) => "Transform each element",
            Operation::Sort => "Sort array",
            Operation::SortBy(_) => "Sort by field",
            Operation::GroupBy(_) => "Group by field",
            Operation::Unique => "Get unique values",
            Operation::UniqueBy(_) => "Get unique by field",
            Operation::Reverse => "Reverse array",
            Operation::Keys => "Get object keys",
            Operation::Values => "Get object values",
            Operation::Length => "Get length",
            Operation::Type => "Get type",
            Operation::Has(_) => "Check if key exists",
            Operation::Contains(_) => "Check if contains value",
            Operation::StartsWith(_) => "Check if starts with",
            Operation::EndsWith(_) => "Check if ends with",
            Operation::Add => "Sum array elements",
            Operation::Min => "Get minimum value",
            Operation::Max => "Get maximum value",
            Operation::First => "Get first element",
            Operation::Last => "Get last element",
            Operation::Flatten => "Flatten array",
            Operation::FlattenDepth(_) => "Flatten to depth",
            Operation::ToEntries => "Convert to entries",
            Operation::FromEntries => "Convert from entries",
            Operation::Split(_) => "Split string",
            Operation::Join(_) => "Join array",
            Operation::Raw(_) => "Custom expression",
        }
    }

    /// Get operation category
    pub fn category(&self) -> OperationCategory {
        match self {
            Operation::Identity | Operation::Field(_) => OperationCategory::Access,
            Operation::ArrayIterator | Operation::ArrayIndex(_) | Operation::ArraySlice(_, _) => {
                OperationCategory::Array
            }
            Operation::Select(_)
            | Operation::Has(_)
            | Operation::Contains(_)
            | Operation::StartsWith(_)
            | Operation::EndsWith(_) => OperationCategory::Filter,
            Operation::Map(_)
            | Operation::Sort
            | Operation::SortBy(_)
            | Operation::GroupBy(_)
            | Operation::Unique
            | Operation::UniqueBy(_)
            | Operation::Reverse => OperationCategory::Transform,
            Operation::Keys
            | Operation::Values
            | Operation::Length
            | Operation::Type
            | Operation::First
            | Operation::Last
            | Operation::ToEntries
            | Operation::FromEntries => OperationCategory::Extract,
            Operation::Add | Operation::Min | Operation::Max => OperationCategory::Aggregate,
            Operation::Flatten
            | Operation::FlattenDepth(_)
            | Operation::Split(_)
            | Operation::Join(_) => OperationCategory::String,
            Operation::Raw(_) => OperationCategory::Custom,
        }
    }
}

impl fmt::Display for Operation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Operation::Identity => ".".to_string(),
            Operation::Field(name) => format!(".{}", name),
            Operation::ArrayIterator => ".[]".to_string(),
            Operation::ArrayIndex(idx) => format!(".[{}]", idx),
            Operation::ArraySlice(start, end) => {
                let start_str = start.map(|n| n.to_string()).unwrap_or_default();
                let end_str = end.map(|n| n.to_string()).unwrap_or_default();
                format!(".[{}:{}]", start_str, end_str)
            }
            Operation::Select(cond) => format!("select({})", cond),
            Operation::Map(expr) => format!("map({})", expr),
            Operation::Sort => "sort".to_string(),
            Operation::SortBy(field) => format!("sort_by({})", field),
            Operation::GroupBy(field) => format!("group_by({})", field),
            Operation::Unique => "unique".to_string(),
            Operation::UniqueBy(field) => format!("unique_by({})", field),
            Operation::Reverse => "reverse".to_string(),
            Operation::Keys => "keys".to_string(),
            Operation::Values => "values".to_string(),
            Operation::Length => "length".to_string(),
            Operation::Type => "type".to_string(),
            Operation::Has(key) => format!("has(\"{}\")", key),
            Operation::Contains(val) => format!("contains({})", val),
            Operation::StartsWith(val) => format!("startswith(\"{}\")", val),
            Operation::EndsWith(val) => format!("endswith(\"{}\")", val),
            Operation::Add => "add".to_string(),
            Operation::Min => "min".to_string(),
            Operation::Max => "max".to_string(),
            Operation::First => "first".to_string(),
            Operation::Last => "last".to_string(),
            Operation::Flatten => "flatten".to_string(),
            Operation::FlattenDepth(n) => format!("flatten({})", n),
            Operation::ToEntries => "to_entries".to_string(),
            Operation::FromEntries => "from_entries".to_string(),
            Operation::Split(delim) => format!("split(\"{}\")", delim),
            Operation::Join(sep) => format!("join(\"{}\")", sep),
            Operation::Raw(expr) => expr.clone(),
        };
        write!(f, "{}", s)
    }
}

/// Categories of operations
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationCategory {
    Access,
    Array,
    Filter,
    Transform,
    Extract,
    Aggregate,
    String,
    Custom,
}

impl fmt::Display for OperationCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            OperationCategory::Access => "Access",
            OperationCategory::Array => "Array",
            OperationCategory::Filter => "Filter",
            OperationCategory::Transform => "Transform",
            OperationCategory::Extract => "Extract",
            OperationCategory::Aggregate => "Aggregate",
            OperationCategory::String => "String",
            OperationCategory::Custom => "Custom",
        };
        write!(f, "{}", s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_operation_display() {
        assert_eq!(Operation::Identity.to_string(), ".");
        assert_eq!(Operation::Field("name".to_string()).to_string(), ".name");
        assert_eq!(Operation::ArrayIterator.to_string(), ".[]");
        assert_eq!(
            Operation::Select(".active".to_string()).to_string(),
            "select(.active)"
        );
    }

    #[test]
    fn test_operation_category() {
        assert_eq!(Operation::Identity.category(), OperationCategory::Access);
        assert_eq!(
            Operation::ArrayIterator.category(),
            OperationCategory::Array
        );
        assert_eq!(
            Operation::Select("true".to_string()).category(),
            OperationCategory::Filter
        );
    }
}
