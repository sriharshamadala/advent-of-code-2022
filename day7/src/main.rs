// We technically don't need RC as there is no many-to-one relation in this graph.
use std::cell::RefCell;
use std::rc::Rc;

struct TreeNode {
    pub value: u32,
    pub children: Vec<Rc<RefCell<TreeNode>>>,
    pub parent: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    pub  fn new() -> TreeNode {
        TreeNode { value: 0, children: Vec::new(), parent: None }
    }

    pub fn add_child(&mut self, new_node: Rc<RefCell<TreeNode>>) {
        self.children.push(new_node);
    }

    pub fn get_parent(&self) -> Option<Rc<RefCell<TreeNode>>> {
        self.parent.clone()
    }

    pub fn get(&self) -> u32 {
        self.value
    }

    pub fn set(&mut self, value: u32) {
        self.value = value;
    }

    pub fn print(&self) -> String {

        return String::from("[")
            + &self.value.to_string() + " "
            + &self
            .children
            .iter()
            .map(|tn| tn.borrow().print())
            .collect::<Vec<String>>()
            .join(",")
            + "]";
    }
}

fn main() {
    let root = Rc::new(RefCell::new(TreeNode::new()));
    let mut current = Rc::clone(&root);
    root.borrow_mut().set(2);
    let child1 = Rc::new(RefCell::new(TreeNode::new()));
    let mut child1_copy = Rc::clone(&child1);
    let child11 = Rc::new(RefCell::new(TreeNode::new()));
    let child2 = Rc::new(RefCell::new(TreeNode::new()));
    current.borrow_mut().add_child(child1);
    current.borrow_mut().add_child(child2);
    child1_copy.borrow_mut().add_child(child11);
    println!("{}", current.borrow().print());
}
