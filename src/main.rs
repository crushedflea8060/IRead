use std::env;
use std::process;
use std::path::{PathBuf};
use std::fs::{File};
use std::time::UNIX_EPOCH;
use std::io::Read;
use std::os::unix::fs::PermissionsExt;

//note that the \x1b[38;5;11m blobs of text are ansii escape codes, 9m for red, 11m for yellow, 7m for white.
struct DataSize;
impl DataSize {
    pub const KB: u64 = 1024;
    pub const MB: u64 = 1024 * Self::KB;
    pub const GB: u64 = 1024 * Self::MB;
}

fn main()
{
	let args: Vec<String> = env::args().collect();
        if args.len() < 2
        {
                println!("\x1b[38;5;9mInvalid number of arguments. \nUsage: iread <Path>\x1b[38;5;7m");
                process::exit(1);
        }
	println!("------------------------------------>");
	for arg in args.iter().skip(1){
		match iread(arg) {
            		Ok(()) => println!("\x1b[38;5;11m------------------------------------>\x1b[38;5;7m"),
            		Err(e) => eprintln!("\x1b[38;5;9m------------------------------------>\nError reading file or directory: {} \n------------------------------------>\x1b[38;5;7m", e),
        	}
	}
	println!("\x1b[38;5;7m");	
}
fn iread(arg: &str) -> std::io::Result<()>{
	let path_name = check_path(arg); //get path
	println!("Path \"{}\" : ", path_name.to_string_lossy());
	let mut file = File::open(&path_name)?; //open the file
	let attributes = file.metadata()?;
	println!("{}", output_length(attributes.len()));
	println!("Permissions (unix): {:o}", attributes.permissions().mode());
	let _ = output_times(&attributes);
	
	if attributes.is_dir()
	{
		let paths = std::fs::read_dir(path_name)?;
		println!("Directory Contents:\n\x1b[38;5;11m------------------------------------>\x1b[38;5;7m");
    		for path in paths {
        		println!("{:?}", path?.file_name());
    		}
	}
	else if attributes.is_file()
	{
		let mut contents = String::new();
		let _ = file.read_to_string(&mut contents);
		println!("File Contents:\n\x1b[38;5;11m------------------------------------>\x1b[38;5;7m");
		println!("{}", contents);
	}
	else if attributes.is_symlink()
	{
		println!("\x1b[38;5;11m------------------------------------>\x1b[38;5;7m\nThis is a symlink!, continuing on..");
		return iread(&std::fs::canonicalize(&path_name)?.to_string_lossy());
	}	
	else
	{
		println!("\x1b[38;5;9mSomething went wrong.");
		let _ = Err::<&str, String>(String::from("File is unknown type"));
	}	
	Ok(())
}

fn check_path(attempt: &str) -> PathBuf
{
	let pathname = PathBuf::from(attempt);
        if !pathname.exists()
        {
                println!("\x1b[38;5;9mInvalid path.\x1b[38;5;7m");
		process::exit(1);
        }
	return pathname;
}

fn output_length(file_len: u64) -> String {
	
	let file_bytes = file_len % DataSize::KB;
        let file_kilobytes = file_len / DataSize::KB;
        let file_megabytes = file_len / DataSize::MB;
        let file_gigabytes = file_len / DataSize::GB;
        return format!("Total size: {}B {}KB {}MB {}GB", file_bytes, file_kilobytes, file_megabytes, file_gigabytes);
}
fn output_times(attributes: &std::fs::Metadata) -> std::io::Result<()>
{
	let last_modified = unix_to_datetime(attributes.modified()?.duration_since(UNIX_EPOCH).expect("Time went backwards").as_secs() as i64);
        let last_accessed = unix_to_datetime(attributes.accessed()?.duration_since(UNIX_EPOCH).expect("Time went backwards").as_secs() as i64);
        let creation = unix_to_datetime(attributes.created()?.duration_since(UNIX_EPOCH).expect("Time went backwards").as_secs() as i64);
        println!("Modified: {}/{}/{}", last_modified.day, last_modified.month, last_modified.year);
        println!("Accessed: {}/{}/{}", last_accessed.day, last_accessed.month, last_accessed.year);
        println!("Created: {}/{}/{}", creation.day, creation.month, creation.year);
	Ok(())
}
//I did NOT make this, I googled this.
struct DateTime {
    year: i32,
    month: u32,
    day: u32,
}

fn unix_to_datetime(timestamp: i64) -> DateTime {
    // 1. Extract the time of day components
    let seconds_in_day = 86400;
    

    // 2. Shift epoch from 1970-01-01 to 0000-03-01 to simplify leap years
    let days_since_unix = timestamp.div_euclid(seconds_in_day);
    let days_from_hinnant_epoch = days_since_unix + 719468; 

    // Compute the era (400-year cycle)
    let era = days_from_hinnant_epoch.div_euclid(146097);
    let day_of_era = days_from_hinnant_epoch.rem_euclid(146097);

    // Compute the year within the era
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36524 - day_of_era / 146097) / 365;
    let mut year = (year_of_era + era * 400) as i32;
    
    // Compute day of the year (starting in March)
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    
    // Compute month and day
    let month_internal = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_internal + 2) / 5 + 1) as u32;
    let month = (month_internal + if month_internal < 10 { 3 } else { -9 }) as u32;

    // Adjust year back if the shifted month belongs to the previous calendar year
    if month <= 2 {
        year += 1;
    }

    DateTime { year, month, day }
}
