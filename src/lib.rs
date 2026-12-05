use std::io;

use io::BufWriter;
use io::Write;

use io::BufRead;
use io::Read;

pub fn nolf2parsed_std(nolf: &[u8]) -> Result<f32, io::Error> {
    let s: &str = std::str::from_utf8(nolf).map_err(io::Error::other)?;
    str::parse(s).map_err(io::Error::other)
}

#[cfg(feature = "fastfloat2")]
pub fn nolf2parsed_ext(nolf: &[u8]) -> Result<f32, io::Error> {
    fast_float2::parse(nolf).map_err(|_| io::Error::other("unable to parse the float-like"))
}

#[cfg(feature = "fastfloat2")]
pub fn nolf2parsed(nolf: &[u8]) -> Result<f32, io::Error> {
    nolf2parsed_ext(nolf)
}

#[cfg(not(feature = "fastfloat2"))]
pub fn nolf2parsed(nolf: &[u8]) -> Result<f32, io::Error> {
    nolf2parsed_std(nolf)
}

pub fn bytes2real2wtr<W>(nolf: &[u8], wtr: &mut W) -> Result<(), io::Error>
where
    W: Write,
{
    let parsed: f32 = nolf2parsed(nolf)?;
    let le: [u8; 4] = parsed.to_le_bytes();
    wtr.write_all(&le)?;
    Ok(())
}

pub fn rdr2reals2le2wtr<R, W>(
    mut rdr: R,
    mut wtr: W,
    hwm: u8,
    max_line: u8,
    line_char: u8,
) -> Result<(), io::Error>
where
    R: BufRead,
    W: Write,
{
    let mut buf: Vec<u8> = Vec::with_capacity(max_line.into());
    let r2: &mut R = &mut rdr;
    loop {
        buf.clear();

        let mut taken = r2.take(max_line.into());
        let cnt: usize = taken.read_until(line_char, &mut buf)?;

        let line: &[u8] = &buf;
        let olast: Option<&u8> = line.last();
        let Some(last) = olast else {
            return wtr.flush();
        };

        if line_char.eq(last) {
            let end: usize = cnt - 1;
            let nolf: &[u8] = &buf[..end];
            bytes2real2wtr(nolf, &mut wtr)?;
            continue;
        }

        let ushwm: usize = hwm.into();
        if ushwm <= cnt {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("too long line: {cnt} >= {ushwm}"),
            ));
        }

        let nolf: &[u8] = &buf;
        bytes2real2wtr(nolf, &mut wtr)?;
    }
}

pub const HWM_DEFAULT: u8 = 32;
pub const MAX_LINE_LEN_DEFAULT: u8 = 64;
pub const LINE_CHAR_DEFAULT: u8 = 0x0a;

pub struct Config {
    pub high_water_mark: u8,
    pub max_line_len: u8,
    pub line_char: u8,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            high_water_mark: HWM_DEFAULT,
            max_line_len: MAX_LINE_LEN_DEFAULT,
            line_char: LINE_CHAR_DEFAULT,
        }
    }
}

impl Config {
    pub fn rdr2wtr<R, W>(&self, rdr: R, wtr: W) -> Result<(), io::Error>
    where
        R: BufRead,
        W: Write,
    {
        rdr2reals2le2wtr(
            rdr,
            wtr,
            self.high_water_mark,
            self.max_line_len,
            self.line_char,
        )
    }
}

impl Config {
    pub fn stdin2reals2le2stdout(&self) -> Result<(), io::Error> {
        let o = io::stdout();
        let mut ol = o.lock();
        self.rdr2wtr(io::stdin().lock(), BufWriter::new(&mut ol))?;
        ol.flush()
    }
}
