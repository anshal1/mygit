use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::PathBuf,
};

use time::{OffsetDateTime, UtcOffset};

use crate::actions::actions::actions::{Commit, CommitVal};

fn pad_number(num: &String) -> String {
    let mut string = String::from("0");
    string.push_str(num);
    string
}

pub fn format_dat_time(now: OffsetDateTime) -> String {
    let date = format!(
        "{:?} {} {} {}",
        now.weekday(),
        now.day(),
        now.month(),
        now.year()
    );
    let hour = if now.hour() > 12 {
        pad_number(&(now.hour() - 12).to_string())
    } else {
        now.hour().to_string()
    };
    let minute = if now.minute() <= 9 {
        pad_number(&now.minute().to_string())
    } else {
        now.minute().to_string()
    };
    let time = format!(
        "{}:{} {}",
        hour,
        minute,
        if now.hour() > 12 { "PM" } else { "AM" }
    );
    format!("{date} {time}")
}

pub fn utc_date_time() -> i64 {
    let now = OffsetDateTime::now_utc();
    now.unix_timestamp()
}

pub fn local_date_time(unix_timestamp: i64) -> String {
    let utc = OffsetDateTime::from_unix_timestamp(unix_timestamp).unwrap();

    let offset = UtcOffset::local_offset_at(utc).expect("Failed to determine system timezone");

    let local = utc.to_offset(offset);

    format_dat_time(local)
}

// limit 0 means all the logs
pub fn paginated_log_reader(log_file_path: PathBuf, _limit: usize) -> Vec<CommitVal> {
    let file = File::open(log_file_path).unwrap();
    let buff = BufReader::new(file);
    let mut buffer = String::new();
    for line in buff.lines() {
        let line = line.unwrap();
        buffer.push_str(&line);
    }
    let json_log: Commit = serde_json::from_str(&buffer).unwrap();
    json_log.commits
}

pub fn format_log(log: &CommitVal) -> String {
    let file_name: Vec<&str> = log.path.split("/").collect();
    let file_name = file_name[file_name.len() - 1];
    format!(
        "Filename: {}
Commit: {}
Date: {}
        ",
        file_name,
        log.commit_message,
        local_date_time(log.date.parse::<i64>().unwrap())
    )
}
