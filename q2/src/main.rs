use self::LinkedList::*;
use im::list::*;
#[derive(Debug, PartialEq)]

pub enum LinkedList<T>{
    Tail,
    Head(List<T>),
}
impl<T> LinkedList<T>{
    pub fn empty() -> Self {
        Tail
    }

    pub fn new(t: T) -> Self {
        Head(cons(t, List::new()))
    }

    pub fn push(self, t: T) -> Self {
        match self {
            Tail => Head(cons(t, List::new())),
            Head(lst) => Head(cons(t, lst)),
        }
    }

    pub fn push_back(&mut self, t: T){
        match self {
            Tail => *self = Head(cons(t, List::new())),
            Head(lst) => {
                let new_list = lst.push_back(t);
                *lst = new_list;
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
        l = l.push(4);
        assert_eq!(l,Head(cons(4, cons(3, List::new()))));
        l.push_back(2);
        assert_eq!(l,Head(cons(4, cons(3, cons(2,
        List::new())))));
    }
}

fn main(){
}