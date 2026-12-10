// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 oxml. All rights reserved.

//! Names recently interned, looked up by how they were spelled.
//!
//! A document repeats a handful of names thousands of times, and every
//! repetition used to be resolved from scratch: split at the colon,
//! the prefix looked up in the namespace stack, the local part found in
//! an ordered map by string comparison, and each candidate's namespace
//! URI compared. This remembers the last name seen in each of a few
//! dozen slots, so a repeated name costs one comparison of its spelling.
//!
//! A hit is only ever a name that was interned before under the same
//! namespace bindings, so it resolves to the same id and could raise no
//! error. A miss -- including a collision, which simply overwrites the
//! slot -- falls back to the ordered map, so a document crafted to
//! collide costs what every name cost before, never more.

use crate::tree::{Document, NameId};

/// Slots in the cache: a power of two.
const SLOTS: usize = 64;

/// One remembered name.
#[derive(Clone, Copy)]
struct Entry {
    /// The interned id; meaningful only when `used`.
    id: u32,
    /// The namespace scope it was resolved under
    /// (`Namespaces::scope_id`).
    scope: u64,
    /// Whether it was an element name, which takes the default
    /// namespace, rather than an attribute name, which does not.
    element: bool,
    used: bool,
}

impl Entry {
    const EMPTY: Self = Self {
        id: 0,
        scope: 0,
        element: false,
        used: false,
    };
}

/// The cache. See the module documentation.
pub(crate) struct Recent {
    slots: [Entry; SLOTS],
}

impl Recent {
    pub(crate) const fn new() -> Self {
        Self {
            slots: [Entry::EMPTY; SLOTS],
        }
    }

    /// Forget everything, for when the ids it holds stop meaning
    /// anything: the streaming reader empties its name table.
    pub(crate) fn clear(&mut self) {
        self.slots = [Entry::EMPTY; SLOTS];
    }

    /// Which slot a spelling uses: its length and its first and last
    /// bytes, which tell a document's few names apart cheaply.
    fn slot(qname: &str, element: bool) -> usize {
        let bytes = qname.as_bytes();
        let first = usize::from(bytes.first().copied().unwrap_or(0));
        let last = usize::from(bytes.last().copied().unwrap_or(0));
        (bytes.len().wrapping_mul(31) ^ first.wrapping_mul(7) ^ last)
            .wrapping_add(usize::from(element))
            & (SLOTS - 1)
    }

    /// The id `qname` was interned as, if it was the last name seen in
    /// its slot and was resolved under the same scope.
    pub(crate) fn get(
        &self,
        qname: &str,
        scope: u64,
        element: bool,
        doc: &Document,
    ) -> Option<NameId> {
        let e = self.slots[Self::slot(qname, element)];
        if !e.used || e.scope != scope || e.element != element {
            return None;
        }
        let i = e.id as usize;
        let local = doc.names.get(i)?.local.as_str();
        let prefix = doc.name_prefixes.get(i)?.as_deref();
        spelled(qname, prefix, local).then_some(NameId(e.id))
    }

    /// Remember that `qname` was interned as `id` under `scope`.
    pub(crate) fn put(
        &mut self,
        qname: &str,
        scope: u64,
        element: bool,
        id: NameId,
    ) {
        self.slots[Self::slot(qname, element)] = Entry {
            id: id.0,
            scope,
            element,
            used: true,
        };
    }
}

/// Whether `qname` is spelled `prefix:local`, or `local` alone.
fn spelled(qname: &str, prefix: Option<&str>, local: &str) -> bool {
    match prefix {
        None => qname == local,
        Some(p) => {
            qname.len() == p.len() + 1 + local.len()
                && qname.as_bytes().get(p.len()) == Some(&b':')
                && qname.starts_with(p)
                && qname.ends_with(local)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spelling_is_compared_exactly() {
        assert!(spelled("a:b", Some("a"), "b"));
        assert!(spelled("b", None, "b"));
        assert!(!spelled("ab:", Some("a"), "b"));
        assert!(!spelled("a:bc", Some("a"), "b"));
        assert!(!spelled("x:b", Some("a"), "b"));
    }
}
