use clap::Parser;
use models::{Condition, Hospital, Doctor, PersonalInformation, Patient, format_time};
use std::rc::Rc;

mod btree;
mod gui;
mod models;

// ---------------------------------------------------------------------------
// Command-line flags (issue #13)
// ---------------------------------------------------------------------------
/// Command-line flags, handled by the `clap` crate.
///
/// We use clap's "derive" way: we only write the struct and clap builds the parser from it.
/// - `--help` / `-h` is made by clap on its own, the text comes from the `///` lines below.
/// - `--version` / `-V` is made by `#[command(version)]`, it reads the version from Cargo.toml.
/// - `--terminal` / `-t` and `--doctors` / `-d` are our own flags. `short` takes the first
///   letter of the field name and `long` takes the whole name.
///
/// A `bool` flag is `false` if the user did not type it and `true` if they did.
#[derive(Parser, Debug)]
#[command(version, about = "A hospital simulation: patients, doctors, and a priority queue.")]
struct Cli {
    /// Run in the terminal instead of opening the SFML window
    #[arg(short, long)]
    terminal: bool,

    /// Print every doctor with their shift and specialties, then exit
    #[arg(short, long)]
    doctors: bool,
}

/// Helper function to ease the creation of [`Vec<Condition>`].
fn conditions(conditions: impl Into<Vec<(&'static str, u8)>>) -> Vec<Condition> {
    conditions.into().iter()
        .map(|(condition, severity)| Condition::new(*condition, *severity))
        .collect()
}

/// Initialize a [`Hospital`] with hardcoded doctors and patients.
///
/// Data generated from the following sources:
/// * <https://www.name-generator.org.uk/quick/>
/// * <https://www.random.org/calendar-dates/?num=25&start_day=9&start_month=11&start_year=1955&end_day=31&end_month=12&end_year=2003&mondays=on&tuesdays=on&wednesdays=on&thursdays=on&fridays=on&saturdays=on&sundays=on&display=2&format=html&rnd=new>
/// * <https://plagueinc.wiki.gg/wiki/Symptoms>
///
/// Timekeeping: every doctor has a shift (`with_shift`, hours of the day;
/// three 12-hour crews: 6-18, 12-24 and 18-6 over midnight) and
/// some patients walk in later than the opening time (`arriving_at`, minutes after 06:00).
fn initialize_hospital() -> Hospital {
    let mut hospital = Hospital::new();

    // Doctors
    hospital.add_doctor(Doctor::new(PersonalInformation::new("John",        "Parkinsons",   "1996-12-05"), conditions([("Parkinsons", 10), ("Arthritis", 6)])).with_shift(6, 18));
    hospital.add_doctor(Doctor::new(PersonalInformation::new("Arthur",      "Smith",        "1989-07-15"), conditions([("Leukemia", 8), ("Arthritis", 3)])).with_shift(6, 18));
    hospital.add_doctor(Doctor::new(PersonalInformation::new("Michael",     "Maxwell",      "1988-07-15"), conditions([("Pneumonia", 10)])).with_shift(6, 18));
    hospital.add_doctor(Doctor::new(PersonalInformation::new("Osman",       "Wills",        "1999-02-25"), conditions([("Cysts", 10), ("Necrosis", 4)])).with_shift(6, 18));
    hospital.add_doctor(Doctor::new(PersonalInformation::new("Max",         "Watts",        "1980-08-18"), conditions([("Pulmonary Oedema", 10), ("Internal Haemorrhaging", 9)])).with_shift(6, 18));
    hospital.add_doctor(Doctor::new(PersonalInformation::new("Vera",        "Martin",       "1986-12-13"), conditions([("Pulmonary Fibrosis", 8)])).with_shift(12, 24));
    hospital.add_doctor(Doctor::new(PersonalInformation::new("Patrick",     "Coleman",      "1988-02-10"), conditions([("Systemic Infection", 9), ("Necrosis", 10)])).with_shift(12, 24));
    hospital.add_doctor(Doctor::new(PersonalInformation::new("Habiba",      "Matthews",     "1989-03-02"), conditions([("Seizures", 10), ("Epilepsy", 10)])).with_shift(18, 6));
    hospital.add_doctor(Doctor::new(PersonalInformation::new("Tyrese",      "Costello",     "1989-12-31"), conditions([("Total Organ Failure", 8), ("Abscesses", 10), ("Cysts", 7)])).with_shift(18, 6));
    hospital.add_doctor(Doctor::new(PersonalInformation::new("Conor",       "Ward",         "1990-03-14"), conditions([("Immune Suppression", 9), ("Coma", 9)])).with_shift(12, 24));
    hospital.add_doctor(Doctor::new(PersonalInformation::new("Chanelle",    "Nicholson",    "1991-10-09"), conditions([("Hypoxia", 10), ("Anemia", 10)])).with_shift(6, 18));
    hospital.add_doctor(Doctor::new(PersonalInformation::new("Tillie",      "Hale",         "1994-05-18"), conditions([("Internal Haemorrhaging", 10)])).with_shift(6, 18));
    hospital.add_doctor(Doctor::new(PersonalInformation::new("Benedict",    "Skinner",      "1995-07-30"), conditions([("Pulmonary Fibrosis", 8)])).with_shift(12, 24));
    hospital.add_doctor(Doctor::new(PersonalInformation::new("Thea",        "Mcbride",      "1996-11-11"), conditions([("Hypoxia", 9), ("Total Organ Failure", 10)])).with_shift(12, 24));
    hospital.add_doctor(Doctor::new(PersonalInformation::new("Hajra",       "Baird",        "1997-11-03"), conditions([("Arthritis", 10), ("Rashes", 10)])).with_shift(6, 18));

    // Patients
    hospital.add_patient(Patient::new(PersonalInformation::new("Alex",      "Atwood",       "2003-01-23"), conditions([("Parkinsons", 2)])                                              ));
    hospital.add_patient(Patient::new(PersonalInformation::new("Jason",     "Atwood",       "2003-08-01"), conditions([("Parkinsons", 1), ("Arthritis", 3)])                            ));
    hospital.add_patient(Patient::new(PersonalInformation::new("Jeremy",    "Jeremy",       "2000-01-01"), conditions([("Leukemia", 5)])                                                ));
    hospital.add_patient(Patient::new(PersonalInformation::new("Eli",       "Richards",     "2020-05-05"), conditions([("Pneumonia", 9)])                                               ));
    hospital.add_patient(Patient::new(PersonalInformation::new("Marwa",     "Hubbard",      "1957-03-22"), conditions([("Necrosis", 6), ("Cysts", 1)])                                  ));
    hospital.add_patient(Patient::new(PersonalInformation::new("Kira",      "Alexander",    "1957-08-15"), conditions([("Pulmonary Fibrosis", 5)])                                      ));
    hospital.add_patient(Patient::new(PersonalInformation::new("Callie",    "Burnett",      "1961-12-10"), conditions([("Systemic Infection", 8)])                                      ));
    hospital.add_patient(Patient::new(PersonalInformation::new("Gurniwaz",  "Campbell",     "1962-02-23"), conditions([("Necrosis", 8)])                                                ));
    hospital.add_patient(Patient::new(PersonalInformation::new("Noah",      "Hunter",       "1962-02-25"), conditions([("Cysts", 7)])                                                   ));
    hospital.add_patient(Patient::new(PersonalInformation::new("Che",       "Lamb",         "1962-12-08"), conditions([("Anemia", 6), ("Hypoxia", 4)])                                  ));
    hospital.add_patient(Patient::new(PersonalInformation::new("Kian",      "Chavez",       "1963-10-24"), conditions([("Pulmonary Oedema", 9)])                                        ));
    hospital.add_patient(Patient::new(PersonalInformation::new("Natalia",   "French",       "1966-07-15"), conditions([("Internal Haemorrhaging", 7), ("Systemic Infection", 6)])       ));
    hospital.add_patient(Patient::new(PersonalInformation::new("Deborah",   "Newell",       "1966-10-06"), conditions([("Total Organ Failure", 8)])                                     ));
    hospital.add_patient(Patient::new(PersonalInformation::new("Koby",      "Walsh",        "1966-12-09"), conditions([("Immune Suppression", 4), ("Necrosis", 3)])                     ));
    hospital.add_patient(Patient::new(PersonalInformation::new("Jake",      "Coates",       "1967-06-08"), conditions([("Abscesses", 9)])                                               ));
    hospital.add_patient(Patient::new(PersonalInformation::new("Bartosz",   "Massey",       "1969-03-07"), conditions([("Pneumonia", 5)])                                               ));
    hospital.add_patient(Patient::new(PersonalInformation::new("Zayn",      "Cardenas",     "1970-02-13"), conditions([("Immune Suppression", 9), ("Cysts", 6)])                        ));
    hospital.add_patient(Patient::new(PersonalInformation::new("Wilson",    "Humphrey",     "1973-02-07"), conditions([("Seizures", 7), ("Epilepsy", 9)])                               ));
    hospital.add_patient(Patient::new(PersonalInformation::new("Kobi",      "Le",           "1979-04-19"), conditions([("Coma", 8)])).arriving_at(300));
    hospital.add_patient(Patient::new(PersonalInformation::new("Moshe",     "Goodman",      "1979-07-06"), conditions([("Cysts", 2), ("Rashes", 5)])).arriving_at(300));
    hospital.add_patient(Patient::new(PersonalInformation::new("Lacie",     "Cox",          "1979-09-10"), conditions([("Hypoxia", 6)])                                                 ));
    hospital.add_patient(Patient::new(PersonalInformation::new("Gabrielle", "Cuevas",       "1980-07-25"), conditions([("Pulmonary Fibrosis", 8), ("Hypoxia", 9), ("Seizures", 8)])).arriving_at(240));
    hospital.add_patient(Patient::new(PersonalInformation::new("Sunny",     "McKay",        "1988-04-18"), conditions([("Internal Haemorrhaging", 1), ("Parkinsons", 2)])).arriving_at(180));
    hospital.add_patient(Patient::new(PersonalInformation::new("Conner",    "Kline",        "1989-02-23"), conditions([("Rashes", 8)])).arriving_at(120));
    hospital.add_patient(Patient::new(PersonalInformation::new("Adam",      "Knox",         "1991-06-15"), conditions([("Pneumonia", 4)])).arriving_at(120));
    hospital.add_patient(Patient::new(PersonalInformation::new("Kaylee",    "Fernandez",    "1993-08-28"), conditions([("Necrosis", 8), ("Cysts", 9), ("Epilepsy", 9), ("Rashes", 9)])).arriving_at(60));
    hospital.add_patient(Patient::new(PersonalInformation::new("Kaiden",    "Cummings",     "1994-04-16"), conditions([("Coma", 4)])).arriving_at(60));
    hospital.add_patient(Patient::new(PersonalInformation::new("Teddy",     "Leonard",      "2001-01-09"), conditions([("Total Organ Failure", 10), ("Coma", 9)])).arriving_at(180));
    hospital.add_patient(Patient::new(PersonalInformation::new("Esha",      "Gallagher",    "2001-09-05"), conditions([("Parkinsons", 8)])).arriving_at(240));

    // Populate the `doctors_by_condition` field.
    for doctor in hospital.doctors.inorder() {
        for condition in &doctor.borrow().conditions {
            hospital.doctors_by_condition.entry(Rc::clone(&condition.condition)).or_default()
                .entry(condition.severity)
                .or_default()
                .push(Rc::clone(doctor));
        }
    }

    hospital.total_patients = hospital.patients.len();

    // The priority queue is built by `Hospital::start()` because queued patients depends on the clock.
    hospital
}

fn main() {
    // Read the flags. We use `try_parse` and not `parse` so the error is a value
    // we can look at ourselves (like a try/catch) instead of clap quitting by itself.
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) => {
            // `--help` and `--version` also come here, because clap sees them as a "stop" case.
            // `error.exit()` prints the right text (help, version or the error message)
            // and quits with the right exit code, so we do not need to check which one it was.
            error.exit();
        }
    };

    let mut hospital = initialize_hospital();

    // --doctors: only print the doctors and stop. The simulation is never started.
    if cli.doctors {
        print_doctors(&hospital);
        return;
    }

    // Time 0: the clock reads 06:00 and the first doctors take the first patients.
    hospital.start();
    hospital.print_status();

    // --terminal: skip the window completely and go to the text version.
    if cli.terminal {
        run_terminal(&mut hospital);
        return;
    }

    // No flag: try the window first.
    match gui::run(&mut hospital) {
        Ok(()) => return,
        Err(error) => eprintln!("Could not open the window ({error}), using the terminal instead."),
    }

    // The window failed so we end up here.
    run_terminal(&mut hospital);
}

/// Prints every doctor with their shift and the conditions they treat (`--doctors`).
///
/// Written with simple loops on purpose, one doctor per line, for example:
/// `Dr. John Parkinsons | shift 06:00-18:00 | Parkinsons (10), Arthritis (6)`
fn print_doctors(hospital: &Hospital) {
    // `inorder()` gives the doctors from the BTree in sorted order.
    let all_doctors = hospital.doctors.inorder();

    if all_doctors.is_empty() {
        println!("There are no doctors in the hospital.");
        return;
    }

    for doctor_ref in all_doctors {
        // `try_borrow` returns an Err if somebody else is mutating the doctor right now.
        // That should not happen here, but `borrow` would panic so we check anyway.
        let doctor = match doctor_ref.try_borrow() {
            Ok(doctor) => doctor,
            Err(error) => {
                eprintln!("Skipping a doctor that could not be read: {error}");
                continue;
            }
        };

        // The conditions are in a BinaryHeap, which has no nice order when looped over.
        // `into_sorted_vec` gives lowest severity first, so below we loop from the back.
        let sorted = doctor.conditions.clone().into_sorted_vec();

        let mut specialties = String::new();
        for condition in sorted.iter().rev() {
            // Put ", " between the conditions but not before the first one.
            if !specialties.is_empty() {
                specialties.push_str(", ");
            }
            // Condition has a Display that looks like "Arthritis (6)".
            specialties.push_str(&condition.to_string());
        }

        // {:02} pads the hour to two digits so 6 prints as 06.
        println!("{} | shift {:02}:00-{:02}:00 | {}",
            doctor, doctor.shift.start, doctor.shift.end, specialties);
    }
}

/// The text version of the sim loop.
fn run_terminal(hospital: &mut Hospital) {
    // Sim loop. Catch blocks too.
    // Time only moves when the user asks for it: ENTER = one tick (15 min), q = quit.
    loop {
        if hospital.is_finished() {
            println!("Every patient has been discharged. The simulation ended at {}.", format_time(hospital.now));
            break;
        }

        println!("Press ENTER for the next 15 minutes, type a number for that many steps, or q to quit.");

        let mut input = String::new();
        match std::io::stdin().read_line(&mut input) {
            Ok(0) => break, // end of input and Ctrl-D to stop instead of looping forever
            Ok(_) => {}
            Err(error) => {
                eprintln!("Could not read input: {error}");
                break;
            }
        }

        let text = input.trim();
        if text == "q" {
            break;
        }

        // An empty line means 1 step anything else has to be a number.
        let steps: u32 = if text.is_empty() {
            1
        } else {
            match text.parse::<u32>() {
                Ok(number) => number,
                Err(_) => {
                    println!("'{text}' is not a number, try again.");
                    continue;
                }
            }
        };

        for _ in 0..steps {
            if hospital.is_finished() {
                break;
            }
            hospital.tick();
        }
        hospital.print_status();
    }
}
