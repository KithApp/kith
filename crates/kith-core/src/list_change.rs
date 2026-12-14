use std::ops::Range;

use matrix_sdk_ui::eyeball_im::VectorDiff;

#[derive(Clone, Debug)]
pub enum ListChange<T> {
    Append(Vec<T>),
    Clear,
    PushFront(T),
    PushBack(T),
    PopFront,
    PopBack,
    Insert { index: usize, value: T },
    Set { index: usize, value: T },
    Remove { index: usize },
    Truncate { length: usize },
    Reset(Vec<T>),
}

impl<T> ListChange<T> {
    pub(crate) fn from_diff<S: Clone>(diff: VectorDiff<S>, convert: impl Fn(S) -> T) -> Self {
        match diff {
            VectorDiff::Append { values } => {
                Self::Append(values.into_iter().map(convert).collect())
            }
            VectorDiff::Clear => Self::Clear,
            VectorDiff::PushFront { value } => Self::PushFront(convert(value)),
            VectorDiff::PushBack { value } => Self::PushBack(convert(value)),
            VectorDiff::PopFront => Self::PopFront,
            VectorDiff::PopBack => Self::PopBack,
            VectorDiff::Insert { index, value } => Self::Insert {
                index,
                value: convert(value),
            },
            VectorDiff::Set { index, value } => Self::Set {
                index,
                value: convert(value),
            },
            VectorDiff::Remove { index } => Self::Remove { index },
            VectorDiff::Truncate { length } => Self::Truncate { length },
            VectorDiff::Reset { values } => Self::Reset(values.into_iter().map(convert).collect()),
        }
    }

    pub(crate) fn map_ref<U>(&self, convert: impl Fn(&T) -> U) -> ListChange<U> {
        match self {
            Self::Append(values) => ListChange::Append(values.iter().map(convert).collect()),
            Self::Clear => ListChange::Clear,
            Self::PushFront(value) => ListChange::PushFront(convert(value)),
            Self::PushBack(value) => ListChange::PushBack(convert(value)),
            Self::PopFront => ListChange::PopFront,
            Self::PopBack => ListChange::PopBack,
            Self::Insert { index, value } => ListChange::Insert {
                index: *index,
                value: convert(value),
            },
            Self::Set { index, value } => ListChange::Set {
                index: *index,
                value: convert(value),
            },
            Self::Remove { index } => ListChange::Remove { index: *index },
            Self::Truncate { length } => ListChange::Truncate { length: *length },
            Self::Reset(values) => ListChange::Reset(values.iter().map(convert).collect()),
        }
    }

    pub fn map<U>(self, convert: impl Fn(T) -> U) -> ListChange<U> {
        match self {
            Self::Append(values) => ListChange::Append(values.into_iter().map(convert).collect()),
            Self::Clear => ListChange::Clear,
            Self::PushFront(value) => ListChange::PushFront(convert(value)),
            Self::PushBack(value) => ListChange::PushBack(convert(value)),
            Self::PopFront => ListChange::PopFront,
            Self::PopBack => ListChange::PopBack,
            Self::Insert { index, value } => ListChange::Insert {
                index,
                value: convert(value),
            },
            Self::Set { index, value } => ListChange::Set {
                index,
                value: convert(value),
            },
            Self::Remove { index } => ListChange::Remove { index },
            Self::Truncate { length } => ListChange::Truncate { length },
            Self::Reset(values) => ListChange::Reset(values.into_iter().map(convert).collect()),
        }
    }

    pub fn apply(self, list: &mut Vec<T>) -> (Range<usize>, usize) {
        let length = list.len();
        match self {
            Self::Append(values) => {
                let count = values.len();
                list.extend(values);
                (length..length, count)
            }
            Self::Clear => {
                list.clear();
                (0..length, 0)
            }
            Self::PushFront(value) => {
                list.insert(0, value);
                (0..0, 1)
            }
            Self::PushBack(value) => {
                list.push(value);
                (length..length, 1)
            }
            Self::PopFront => {
                list.remove(0);
                (0..1, 0)
            }
            Self::PopBack => {
                list.pop();
                (length - 1..length, 0)
            }
            Self::Insert { index, value } => {
                list.insert(index, value);
                (index..index, 1)
            }
            Self::Set { index, value } => {
                list[index] = value;
                (index..index + 1, 1)
            }
            Self::Remove { index } => {
                list.remove(index);
                (index..index + 1, 0)
            }
            Self::Truncate { length: new_length } => {
                list.truncate(new_length);
                (new_length..length, 0)
            }
            Self::Reset(values) => {
                let count = values.len();
                *list = values;
                (0..length, count)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply_all(list: &mut Vec<u8>, changes: Vec<ListChange<u8>>) -> Vec<(Range<usize>, usize)> {
        changes
            .into_iter()
            .map(|change| change.apply(list))
            .collect()
    }

    #[test]
    fn apply_reports_replaced_range_and_new_count() {
        let mut list = vec![1, 2, 3];
        let splices = apply_all(
            &mut list,
            vec![
                ListChange::PushFront(0),
                ListChange::Set { index: 1, value: 9 },
                ListChange::Remove { index: 2 },
                ListChange::Append(vec![4, 5]),
                ListChange::Truncate { length: 3 },
                ListChange::PopBack,
            ],
        );
        assert_eq!(list, vec![0, 9]);
        assert_eq!(
            splices,
            vec![
                (0..0, 1),
                (1..2, 1),
                (2..3, 0),
                (3..3, 2),
                (3..5, 0),
                (2..3, 0)
            ]
        );
    }

    #[test]
    fn reset_replaces_everything() {
        let mut list = vec![1, 2];
        assert_eq!(ListChange::Reset(vec![7, 8, 9]).apply(&mut list), (0..2, 3));
        assert_eq!(list, vec![7, 8, 9]);
    }
}
