// traits

trait Course {
    fn get_overview(&self) -> String;
    fn set(title: String, instructor_speaker: String, duration_location: String) -> Self;
}
// #[warn(dead_code)]

struct Workshop {
    title: String,
    instructor: String,
    duration: String,
}
struct Seminar {
    title: String,
    speaker: String,
    location: String,
}
impl Course for Workshop {
    fn get_overview(&self) -> String {
        let s = format!(
            " title= {} ,instructor = {} , duration ={}",
            self.title, self.instructor, self.duration
        );

        return s;
    }
    fn set(title: String, instructor_speaker: String, duration_location: String) -> Self {
        return Self {
            title: title,
            instructor: instructor_speaker,
            duration: duration_location,
        };
    }
}

impl Course for Seminar {
    fn get_overview(&self) -> String {
        let s = format!(
            " title= {} ,speaker = {} , location ={}",
            self.title, self.speaker, self.location
        );

        return s;
    }
    fn set(title: String, instructor_speaker: String, duration_location: String) -> Self {
        return Self {
            title: title,
            speaker: instructor_speaker,
            location: duration_location,
        };
    }
}
fn print_cource_overview<T: Course>(t: T) {
    println!("{}", t.get_overview());
}
fn main() {
    let w = Workshop::set(
        String::from("bhai"),
        String::from("muhe"),
        String::from("super-date"),
    );
    let s = Seminar::set(
        String::from("shab"),
        String::from("suii"),
        String::from("dam-date"),
    );
    print_cource_overview(w);
    print_cource_overview(s);
}
