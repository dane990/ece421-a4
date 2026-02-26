#[derive(Debug, PartialEq)]

pub enum LinkedList<T>{
	Tail,
	Head(T,Box<LinkedList<T>>),
}
use self::LinkedList::*;

impl<T> LinkedList<T>{

    // a) return empty list
    pub fn empty() -> Self {
        Tail
    }

    // b) create list with single element
    pub fn new(t: T) -> Self {
        Head(t, Box::new(Tail))
    }

    // c) push front
    pub fn push(self, t: T) -> Self {
        Head(t, Box::new(self))
    }

    // d) push back
    pub fn push_back(&mut self, t: T) {
        match self {
            Tail => {
                *self = Head(t, Box::new(Tail));
            }
            Head(_, next) => {
                next.push_back(t);
            }
        }
    }
}

#[cfg(test)]
mod tests{
	use super::*;
	#[test]
	fn it_works(){
		let mut l = LinkedList::new(3);
		l= l.push(4);
		assert_eq!(l,Head(4,Box::new(Head(3,Box::new(Tail)))));

		l.push_back(2);
		assert_eq!(l,Head(4,Box::new(Head(3,Box::new(Head(2,Box::new(Tail)))))));


	}
}
fn main(){
	
}