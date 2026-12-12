use std::collections::HashMap;
use std::hash::DefaultHasher;
use std::hash::Hash;
use std::hash::Hasher;
use std::rc::Rc;

pub struct Interner {

	map: HashMap<u64, Rc<str>>,

}

impl Interner {

	pub fn new() -> Self {
		Self { map: HashMap::new() }
	}

	pub fn get_or_insert(&mut self, string: Rc<str>) -> Rc<str> {
		let mut hasher = DefaultHasher::new();
		(*string).hash(&mut hasher);
		let hash = hasher.finish();

		let found = self.map.entry(hash).or_insert_with(|| Rc::clone(&string));
		Rc::clone(found)
	}

}
