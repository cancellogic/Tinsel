// arena — one home per kind of thing on stage, with handles that go stale
// safely. Carried over from Pumpkin Patch's organ arena, made generic and typed:
// an Id<Puppet> can't be handed to the item arena by mistake, and a handle to an
// elf who has walked off resolves to None instead of to whoever arrived next.
// That last property is what lets elves point at each other (fondness, grudges,
// "who gave me this coal") without anyone tidying up the pointers.

#![allow(dead_code)] // the world will use all of it once elves move in

use std::marker::PhantomData;

/// A handle into an Arena<T>. Copy, comparable, hashable; meaningless alone.
pub struct Id<T> {
    idx: u32,
    gen: u32,
    _of: PhantomData<fn() -> T>, // fn() -> T: Id<T> is Send/Sync/Copy whatever T is
}

// derive() would demand T: Clone etc.; a handle never needs its target's traits
impl<T> Clone for Id<T> { fn clone(&self) -> Self { *self } }
impl<T> Copy for Id<T> {}
impl<T> PartialEq for Id<T> { fn eq(&self, o: &Self) -> bool { self.idx == o.idx && self.gen == o.gen } }
impl<T> Eq for Id<T> {}
impl<T> std::hash::Hash for Id<T> { fn hash<H: std::hash::Hasher>(&self, h: &mut H) { self.idx.hash(h); self.gen.hash(h); } }
impl<T> std::fmt::Debug for Id<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "#{}.{}", self.idx, self.gen) }
}

struct Slot<T> { gen: u32, it: Option<T> }

pub struct Arena<T> {
    slots: Vec<Slot<T>>,
    free: Vec<u32>,
}

impl<T> Default for Arena<T> { fn default() -> Self { Arena { slots: Vec::new(), free: Vec::new() } } }

impl<T> Arena<T> {
    pub fn new() -> Self { Self::default() }

    // roadmap: reuse a freed slot (its generation already bumped) or append one;
    // build the thing *with* its own id, so it knows its handle from birth.
    pub fn insert_with(&mut self, make: impl FnOnce(Id<T>) -> T) -> Id<T> {
        let idx = match self.free.pop() {
            Some(i) => i,
            None => { self.slots.push(Slot { gen: 0, it: None }); (self.slots.len() - 1) as u32 }
        };
        let id = Id { idx, gen: self.slots[idx as usize].gen, _of: PhantomData };
        self.slots[idx as usize].it = Some(make(id));
        id
    }
    pub fn insert(&mut self, it: T) -> Id<T> { self.insert_with(|_| it) }

    pub fn get(&self, id: Id<T>) -> Option<&T> {
        self.slots.get(id.idx as usize).filter(|s| s.gen == id.gen).and_then(|s| s.it.as_ref())
    }
    pub fn get_mut(&mut self, id: Id<T>) -> Option<&mut T> {
        self.slots.get_mut(id.idx as usize).filter(|s| s.gen == id.gen).and_then(|s| s.it.as_mut())
    }
    pub fn alive(&self, id: Id<T>) -> bool { self.get(id).is_some() }

    /// Take a thing off stage; every handle to it goes stale. Returns it.
    pub fn remove(&mut self, id: Id<T>) -> Option<T> {
        let s = self.slots.get_mut(id.idx as usize)?;
        if s.gen != id.gen { return None; }
        let it = s.it.take()?;
        s.gen = s.gen.wrapping_add(1);
        self.free.push(id.idx);
        Some(it)
    }

    pub fn len(&self) -> usize { self.slots.len() - self.free.len() }
    pub fn ids(&self) -> impl Iterator<Item = Id<T>> + '_ {
        self.slots.iter().enumerate().filter(|(_, s)| s.it.is_some())
            .map(|(i, s)| Id { idx: i as u32, gen: s.gen, _of: PhantomData })
    }
    pub fn iter(&self) -> impl Iterator<Item = (Id<T>, &T)> {
        self.slots.iter().enumerate()
            .filter_map(|(i, s)| s.it.as_ref().map(|t| (Id { idx: i as u32, gen: s.gen, _of: PhantomData }, t)))
    }
    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Id<T>, &mut T)> {
        self.slots.iter_mut().enumerate()
            .filter_map(|(i, s)| { let gen = s.gen; s.it.as_mut().map(|t| (Id { idx: i as u32, gen, _of: PhantomData }, t)) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_departed_elf_s_handle_goes_stale_not_wrong() {
        let mut a: Arena<&str> = Arena::new();
        let jingle = a.insert("Jingle");
        let _ = a.remove(jingle);
        let pip = a.insert("Pip"); // reuses Jingle's slot
        assert_eq!(a.get(jingle), None, "the old handle must not find Pip");
        assert_eq!(a.get(pip), Some(&"Pip"));
        assert_ne!(jingle, pip);
        assert_eq!(a.len(), 1);
        assert_eq!(a.remove(jingle), None, "removing twice is harmless");
    }

    #[test]
    fn a_thing_knows_its_own_id() {
        let mut a: Arena<(Id<u8>, u8)> = Arena::new();
        // the arena's element type here is a pair; its own Id type is Id<(Id<u8>, u8)>,
        // so stash the raw parts via Debug to compare
        let id = a.insert_with(|me| (Id { idx: me.idx, gen: me.gen, _of: PhantomData }, 3));
        let (inner, _) = a.get(id).unwrap();
        assert_eq!((inner.idx, inner.gen), (id.idx, id.gen));
        assert_eq!(a.ids().collect::<Vec<_>>(), vec![id]);
    }
}
