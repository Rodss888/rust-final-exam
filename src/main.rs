
use std::io;

struct Student {
    name: String,
    student_id: String,
    course: String,
}

// Get user input
fn get_input(prompt: &str) -> String {
    println!("{}", prompt);

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_string()
}

// Add student information
fn add_student(students: &mut Vec<Student>) {
    println!("\n--- ADD STUDENT ---");

    let name = get_input("Enter Student Name:");
    let student_id = get_input("Enter Student ID:");
    let course = get_input("Enter Course:");

    if name.is_empty() || student_id.is_empty() || course.is_empty() {
        println!("Error: All fields are required.");
        return;
    }

    if students.iter().any(|s| s.student_id == student_id) {
        println!("Error: Student ID already exists.");
        return;
    }

    let student = Student {
        name,
        student_id,
        course,
    };

    println!("\nStudent added successfully!");
    println!("Name: {}", student.name);
    println!("Student ID: {}", student.student_id);
    println!("Course: {}", student.course);

    students.push(student);
}

// Display all student records
fn display_students(students: &[Student]) {
    println!("\n--- ALL STUDENT RECORDS ---");

    if students.is_empty() {
        println!("No student records found.");
        return;
    }

    for (index, student) in students.iter().enumerate() {
        println!("\nStudent #{}", index + 1);
        println!("Name: {}", student.name);
        println!("Student ID: {}", student.student_id);
        println!("Course: {}", student.course);
        println!("--------------------------------");
    }

    println!("\nTotal Students: {}", students.len());
}

// Search student by ID
fn search_student(students: &[Student]) {
    println!("\n--- SEARCH STUDENT ---");

    let student_id = get_input("Enter Student ID:");

    if student_id.is_empty() {
        println!("Error: Student ID is required.");
        return;
    }

    for student in students {
        if student.student_id == student_id {
            println!("\nStudent found!");
            println!("Name: {}", student.name);
            println!("Student ID: {}", student.student_id);
            println!("Course: {}", student.course);
            return;
        }
    }

    println!("Student not found.");
}

// Main program
fn main() {
    let mut students: Vec<Student> = Vec::new();

    loop {
        println!("\n=========================================");
        println!("  STUDENT INFORMATION MANAGEMENT SYSTEM");
        println!("=========================================");
        println!("1. Add Student");
        println!("2. Display All Students");
        println!("3. Search Student");
        println!("4. Exit");
        println!("=========================================");

        let choice = get_input("Enter your choice:");

        match choice.as_str() {
            "1" => add_student(&mut students),
            "2" => display_students(&students),
            "3" => search_student(&students),
            "4" => {
                println!("Thank you for using the system!");
                break;
            }
            _ => println!("Invalid choice. Please try again."),
        }
    }
}
