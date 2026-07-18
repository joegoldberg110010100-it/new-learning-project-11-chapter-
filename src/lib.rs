pub fn add(x: &i32, y: &i32) -> i32 {
    x + y
}
//=============================================================
pub struct Rectangle {
    width: i32,
    height: i32,
}
impl Rectangle {
    fn can_hold(&self, other: &Rectangle) -> bool{
        self.width > other.width && self.height > other.height  
    }
}
//===============================================================
pub fn add_two(a: &i64) -> i64{
    a + 2
}
//===============================================================
pub fn greeting(name: &str) -> String {
    format!("Hi, {}!", name)
}
//===============================================================
pub fn guess(num: i32) {
    if num > 100 || num < 1 {
        panic!("You input incorrect value!");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exploration() {
        let result = add(&12, &12);
        assert_eq!(result, 24);
    }

    #[test]
    fn can_hold_to_larger() {
        let larger = Rectangle {
            width: 8,
            height: 7,
        };
        let smaller = Rectangle {
            width: 1,
            height: 2,
        };
        assert!(!smaller.can_hold(&larger));
    }

    #[test]
    fn it_add_two() {
        let a = 12;
        assert_eq!(add_two(&a), 14);
    }

    #[test]
    fn greating_someone() {
        let res = greeting("Joe");
        assert!(res.contains("Joe"),
                "Greeting did not contain name, value was `{res}`"
        );
    }

    #[test]
    #[should_panic(expected = "You input")]
    fn greather_that_100() {
        guess(101);
    }
}
