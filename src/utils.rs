use time::{OffsetDateTime, UtcOffset, format_description};

const DATE_FORMAT: &str = "[year]-[month]-[day]";

const TIME_FORMAT: &str = "[hour repr:12]:[minute] [period uppercase]";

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

pub fn utc_date_time() -> String {
    let now = OffsetDateTime::now_utc();
    format_dat_time(now)
}

pub fn local_date_time() -> String {
    let utc = OffsetDateTime::now_utc();

    let offset = UtcOffset::local_offset_at(utc).expect("Failed to determine system timezone");

    let local = utc.to_offset(offset);

    format_dat_time(local)
}
