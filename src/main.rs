use std::io::{self, Write};

// ANSI Colors & Styling
const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const CYAN: &str = "\x1b[36m";
const BLUE: &str = "\x1b[34m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const RED: &str = "\x1b[31m";

struct Student {
    name: String,
    id: String,
    course: String,
}

// Clears the terminal screen so each view stays clean and centered
fn clear_screen() {
    print!("\x1b[2J\x1b[1;1H");
    io::stdout().flush().expect("Failed to flush output");
}

// Pauses execution so the user can read tables/results before returning to the menu
fn pause() {
    println!();
    print!("  {DIM}Press Enter to return to the main menu...{RESET}");
    io::stdout().flush().expect("Failed to flush output");
    let mut dummy = String::new();
    let _ = io::stdin().read_line(&mut dummy);
}

// Truncates long strings with "..." so table borders never shift or break
fn fit_text(text: &str, max_width: usize) -> String {
    let char_count = text.chars().count();
    if char_count <= max_width {
        text.to_string()
    } else {
        let shortened: String = text.chars().take(max_width.saturating_sub(3)).collect();
        format!("{}...", shortened)
    }
}

fn read_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().expect("Failed to flush output");

    let mut input = String::new();
    let bytes = io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    if bytes == 0 {
        println!("\n{CYAN}Input closed. Goodbye!{RESET}");
        std::process::exit(0);
    }
    input.trim().to_string()
}

fn read_required(prompt: &str) -> String {
    loop {
        let value = read_input(prompt);
        if !value.is_empty() {
            return value;
        }
        println!("  {RED}✖ This field cannot be empty. Please try again.{RESET}");
    }
}

// Normalizes Student IDs by removing spaces/hyphens and ignoring uppercase/lowercase
fn normalize_id(id: &str) -> String {
    id.chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .flat_map(|c| c.to_lowercase())
        .collect()
}

fn find_student<'a>(students: &'a [Student], id: &str) -> Option<&'a Student> {
    let target = normalize_id(id);
    students.iter().find(|s| normalize_id(&s.id) == target)
}

fn print_banner(subtitle: &str) {
    println!("  {CYAN}{BOLD}╔════════════════════════════════════════════════════════════╗{RESET}");
    println!("  {CYAN}{BOLD}║         STUDENT INFORMATION MANAGEMENT SYSTEM              ║{RESET}");
    println!("  {CYAN}{BOLD}╠════════════════════════════════════════════════════════════╣{RESET}");
    println!(
        "  {CYAN}{BOLD}║{RESET}  {BLUE}{BOLD}{:<56}{RESET}  {CYAN}{BOLD}║{RESET}",
        subtitle
    );
    println!("  {CYAN}{BOLD}╚════════════════════════════════════════════════════════════╝{RESET}");
}

fn add_student(students: &mut Vec<Student>) {
    clear_screen();
    print_banner("ADD NEW STUDENT RECORD");
    println!();

    // Loop until a strictly unique Student ID is provided
    let id = loop {
        let input_id = read_required(&format!("  {BOLD}Student ID :{RESET} "));
        if let Some(existing) = find_student(students, &input_id) {
            println!(
                "  {RED}✖ Duplicate ID! '{}' is already assigned to {}. Please enter a different ID.{RESET}\n",
                existing.id, existing.name
            );
        } else {
            break input_id;
        }
    };

    let name = read_required(&format!("  {BOLD}Full Name  :{RESET} "));
    let course = read_required(&format!("  {BOLD}Course     :{RESET} "));

    students.push(Student { name, id, course });
    println!("\n  {GREEN}{BOLD}✔ Success:{RESET} {GREEN}Student record has been saved!{RESET}");
    pause();
}

fn print_student_card(student: &Student) {
    println!("  {CYAN}╔══════════════╦════════════════════════════════════════╗{RESET}");
    println!(
        "  {CYAN}║{RESET} {BOLD}Student ID{RESET}   {CYAN}║{RESET} {YELLOW}{BOLD}{:<38}{RESET} {CYAN}║{RESET}",
        fit_text(&student.id, 38)
    );
    println!("  {CYAN}╠══════════════╬════════════════════════════════════════╣{RESET}");
    println!(
        "  {CYAN}║{RESET} {BOLD}Full Name{RESET}    {CYAN}║{RESET} {:<38} {CYAN}║{RESET}",
        fit_text(&student.name, 38)
    );
    println!("  {CYAN}╠══════════════╬════════════════════════════════════════╣{RESET}");
    println!(
        "  {CYAN}║{RESET} {BOLD}Course{RESET}       {CYAN}║{RESET} {GREEN}{:<38}{RESET} {CYAN}║{RESET}",
        fit_text(&student.course, 38)
    );
    println!("  {CYAN}╚══════════════╩════════════════════════════════════════╝{RESET}");
}

fn display_students(students: &[Student]) {
    clear_screen();
    print_banner("ALL STUDENT RECORDS");
    println!();

    if students.is_empty() {
        println!("  {YELLOW}⚠ No student records found in the system.{RESET}");
        pause();
        return;
    }

    // Double-line top border and styled column headers
    println!("  {CYAN}╔══════╦══════════════╦════════════════════════╦══════════════╗{RESET}");
    println!(
        "  {CYAN}║{RESET} {BOLD}{:<4}{RESET} {CYAN}║{RESET} {BOLD}{:<12}{RESET} {CYAN}║{RESET} {BOLD}{:<22}{RESET} {CYAN}║{RESET} {BOLD}{:<12}{RESET} {CYAN}║{RESET}",
        "No.", "Student ID", "Full Name", "Course"
    );
    println!("  {CYAN}╠══════╬══════════════╬════════════════════════╬══════════════╣{RESET}");

    for (index, student) in students.iter().enumerate() {
        println!(
            "  {CYAN}║{RESET} {DIM}{:<4}{RESET} {CYAN}║{RESET} {YELLOW}{:<12}{RESET} {CYAN}║{RESET} {:<22} {CYAN}║{RESET} {GREEN}{:<12}{RESET} {CYAN}║{RESET}",
            index + 1,
            fit_text(&student.id, 12),
            fit_text(&student.name, 22),
            fit_text(&student.course, 12)
        );

        // Prints a horizontal divider line between each student row, and closes at the bottom
        if index < students.len() - 1 {
            println!("  {CYAN}╟──────╫──────────────╫────────────────────────╫──────────────╢{RESET}");
        } else {
            println!("  {CYAN}╚══════╩══════════════╩════════════════════════╩══════════════╝{RESET}");
        }
    }

    println!();
    println!(
        "  {GREEN}{BOLD}✔ Total Enrolled Records:{RESET} {BOLD}{}{RESET}",
        students.len()
    );
    pause();
}

fn search_student(students: &[Student]) {
    clear_screen();
    print_banner("SEARCH STUDENT BY ID");
    println!();

    if students.is_empty() {
        println!("  {YELLOW}⚠ No records available to search.{RESET}");
        pause();
        return;
    }

    let id = read_required(&format!("  {BOLD}Enter Student ID :{RESET} "));
    println!();

    match find_student(students, &id) {
        Some(student) => {
            println!("  {GREEN}{BOLD}✔ Record Found:{RESET}");
            print_student_card(student);
        }
        None => {
            println!("  {YELLOW}⚠ No student found with ID '{}'.{RESET}", id);
        }
    }
    pause();
}

fn main() {
    let mut students: Vec<Student> = Vec::new();

    loop {
        clear_screen();
        let status = format!("MAIN MENU  |  Active Records: {}", students.len());
        print_banner(&status);

        println!();
        println!("    {CYAN}{BOLD}[1]{RESET}  Add Student Information");
        println!("    {CYAN}{BOLD}[2]{RESET}  Display All Student Records");
        println!("    {CYAN}{BOLD}[3]{RESET}  Search Student by ID");
        println!("    {RED}{BOLD}[4]{RESET}  Exit Program");
        println!();
        println!("  {DIM}────────────────────────────────────────────────────────────{RESET}");

        let choice = read_input(&format!("  {BOLD}Select an option (1-4) ❯{RESET} "));

        match choice.as_str() {
            "1" => add_student(&mut students),
            "2" => display_students(&students),
            "3" => search_student(&students),
            "4" => {
                clear_screen();
                println!("  {CYAN}{BOLD}Thank you for using the Student Information Management System.{RESET}");
                println!("  {DIM}Program exited cleanly.{RESET}\n");
                break;
            }
            _ => {
                println!("\n  {RED}✖ Invalid selection. Please enter a number from 1 to 4.{RESET}");
                pause();
            }
        }
    }
}
