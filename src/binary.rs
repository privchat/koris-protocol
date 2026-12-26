//! Koris Binary 1. Only the operation byte goes in msgtrans metadata.
use super::{Error, Reply, LIMIT};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Value as V};

macro_rules! operations {
    ($($name:ident=$id:literal=>$op:literal),+ $(,)?)=>{
        #[derive(Debug,Clone,Copy,PartialEq,Eq)]
        #[repr(u8)]
        pub enum BizType { $($name=$id),+ }
        impl BizType {
            pub fn named(op:&str)->Result<Self,CodecError>{match op{$($op=>Ok(Self::$name),)+_=>Err(InvalidFrame)}}
            pub fn name(self)->&'static str {match self{$(Self::$name=>$op),+}}
        }
        impl TryFrom<u8> for BizType{type Error=CodecError;
            fn try_from(x:u8)->Result<Self,CodecError>{match x{$($id=>Ok(Self::$name),)+_=>Err(InvalidFrame)}}}
    };
}
operations! {
    Hello = 0x01 => "hello",
    Bind = 0x02 => "bind",
    KvRange = 0x10 => "kv.range",
    KvPut = 0x11 => "kv.put",
    KvDeleteRange = 0x12 => "kv.deleterange",
    KvTxn = 0x13 => "kv.txn",
    KvCompact = 0x14 => "kv.compaction",
    WatchSubscribe = 0x20 => "watch.subscribe",
    WatchCancel = 0x21 => "watch.cancel",
    WatchPush = 0x22 => "watch.push",
    Watch = 0x23 => "watch",
    LeaseGrant = 0x30 => "lease.grant",
    LeaseKeepAlive = 0x31 => "lease.keepalive",
    LeaseRevoke = 0x32 => "lease.revoke",
    LeaseTimeToLive = 0x33 => "lease.timetolive",
    Leases = 0x34 => "lease.leases",
    SessionGrant = 0x40 => "session.grant",
    SessionResume = 0x41 => "session.resume",
    SessionProbe = 0x42 => "session.probe",
    PortableGrant = 0x43 => "session.portable.grant",
    PortableResume = 0x44 => "session.portable.resume",
    Authenticate = 0x50 => "auth.authenticate",
    Enable = 0x51 => "auth.enable",
    Disable = 0x52 => "auth.disable",
    AuthStatus = 0x53 => "auth.status",
    UserAdd = 0x54 => "auth.user.add",
    UserGet = 0x55 => "auth.user.get",
    UserList = 0x56 => "auth.user.list",
    UserDelete = 0x57 => "auth.user.delete",
    UserPassword = 0x58 => "auth.user.changepw",
    UserGrant = 0x59 => "auth.user.grant",
    UserRevoke = 0x5a => "auth.user.revoke",
    RoleAdd = 0x5b => "auth.role.add",
    RoleGet = 0x5c => "auth.role.get",
    RoleList = 0x5d => "auth.role.list",
    RoleDelete = 0x5e => "auth.role.delete",
    RoleGrant = 0x5f => "auth.role.grant",
    RoleRevoke = 0x60 => "auth.role.revoke",
    Status = 0x61 => "maintenance.status",
    Alarm = 0x62 => "maintenance.alarm",
    Defrag = 0x63 => "maintenance.defragment",
    Hash = 0x64 => "maintenance.hash",
    HashKv = 0x65 => "maintenance.hashkv",
    Transfer = 0x66 => "maintenance.transfer-leadership",
    Downgrade = 0x67 => "maintenance.downgrade",
    MemberAdd = 0x70 => "cluster.member.add",
    MemberRemove = 0x71 => "cluster.member.remove",
    MemberUpdate = 0x72 => "cluster.member.update",
    MemberList = 0x73 => "cluster.member.list",
    MemberPromote = 0x74 => "cluster.member.promote",
}
pub const WATCH_PUSH: u8 = BizType::WatchPush as u8;
pub const SESSION_PROBE: u8 = BizType::SessionProbe as u8;
#[derive(Debug, PartialEq, Eq)]
pub enum CodecError {
    InvalidFrame,
    TooLarge,
}
use CodecError::{InvalidFrame, TooLarge};
fn size(n: usize) -> R<()> {
    (n <= LIMIT).then_some(()).ok_or(TooLarge)
}
impl std::fmt::Display for CodecError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            InvalidFrame => "invalid binary frame",
            TooLarge => "binary frame too large",
        })
    }
}
impl std::error::Error for CodecError {}
type R<T> = Result<T, CodecError>;
fn check(ok: bool) -> R<()> {
    ok.then_some(()).ok_or(InvalidFrame)
}
pub const HELLO: [u8; 12] = [0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 15];
pub fn negotiate(data: &[u8], cluster: u64) -> R<Vec<u8>> {
    let mut r = Reader::new(data)?;
    let min = r.u16()?;
    let max = r.u16()?;
    check(min == 1 && max >= 1 && cluster != 0)?;
    let caps = r.u64()? & 15;
    r.end()?;
    let mut out = vec![0, 0, 0, 1];
    out.extend(caps.to_be_bytes());
    out.extend(cluster.to_be_bytes());
    Ok(out)
}
pub fn welcome(data: &[u8]) -> R<u64> {
    let mut r = Reader::new(data)?;
    check(r.u16()? == 0 && r.u16()? == 1 && r.u64()? & !15 == 0)?;
    let id = r.u64()?;
    check(id != 0)?;
    r.end()?;
    Ok(id)
}
struct Reader<'a> {
    data: &'a [u8],
    budget: usize,
}
impl<'a> Reader<'a> {
    fn new(data: &'a [u8]) -> R<Self> {
        size(data.len())?;
        Ok(Self {
            data,
            budget: 65536,
        })
    }
    fn take(&mut self, n: usize) -> R<&'a [u8]> {
        let (v, tail) = self.data.split_at_checked(n).ok_or(InvalidFrame)?;
        self.data = tail;
        Ok(v)
    }
    fn byte(&mut self) -> R<u8> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> R<u16> {
        Ok(u16::from_be_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u64(&mut self) -> R<u64> {
        Ok(u64::from_be_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn blob(&mut self) -> R<&'a [u8]> {
        let n = u32::from_be_bytes(self.take(4)?.try_into().unwrap());
        self.take(n as usize)
    }
    fn end(self) -> R<()> {
        check(self.data.is_empty())
    }
    fn value(&mut self, d: u8) -> R<V> {
        check(d <= 24 && self.budget > 0)?;
        self.budget -= 1;
        Ok(match self.byte()? {
            0 => V::Null,
            1 => V::Bool(false),
            2 => V::Bool(true),
            3 => V::from(self.u64()? as i64),
            4 => V::from(self.u64()?),
            5 => V::from(std::str::from_utf8(self.blob()?).map_err(|_| InvalidFrame)?),
            6 => {
                let n = self.u16()?;
                check(n as usize <= self.data.len())?;
                let mut a = Vec::new();
                for _ in 0..n {
                    a.push(self.value(d + 1)?)
                }
                V::Array(a)
            }
            7 => {
                let n = self.u16()?;
                check(n <= 256)?;
                let mut m = serde_json::Map::new();
                for _ in 0..n {
                    let k = crate::fields::name(self.byte()?)?;
                    check(m.insert(k.into(), self.value(d + 1)?).is_none())?;
                }
                V::Object(m)
            }
            8 => V::from(B64.encode(self.blob()?)),
            _ => return Err(InvalidFrame),
        })
    }
}
fn blob(b: &mut Vec<u8>, s: &[u8]) -> R<()> {
    size(s.len())?;
    b.extend((s.len() as u32).to_be_bytes());
    b.extend(s);
    Ok(())
}
fn write(b: &mut Vec<u8>, v: &V, d: u8, field: &str, budget: &mut usize) -> R<()> {
    check(d <= 24 && *budget > 0)?;
    *budget -= 1;
    size(b.len())?;
    match v {
        V::Null => b.push(0),
        V::Bool(x) => b.push(1 + *x as u8),
        V::Number(n) => {
            if let Some(x) = n.as_i64() {
                b.push(3);
                b.extend(x.to_be_bytes())
            } else {
                b.push(4);
                b.extend(n.as_u64().ok_or(InvalidFrame)?.to_be_bytes())
            }
        }
        V::String(s) => {
            if matches!(field, "key" | "value" | "range_end" | "rangeEnd") {
                if let Ok(bytes) = B64.decode(s) {
                    b.push(8);
                    return blob(b, &bytes);
                }
            }
            b.push(5);
            blob(b, s.as_bytes())?
        }
        V::Array(a) => {
            check(a.len() <= 65535)?;
            b.push(6);
            b.extend((a.len() as u16).to_be_bytes());
            for x in a {
                write(b, x, d + 1, "", budget)?
            }
        }
        V::Object(m) => {
            check(m.len() <= 256)?;
            b.push(7);
            b.extend((m.len() as u16).to_be_bytes());
            for (k, x) in m {
                b.push(crate::fields::id(k)?);
                write(b, x, d + 1, k, budget)?
            }
        }
    };
    size(b.len())
}
pub fn encode(v: &V) -> R<Vec<u8>> {
    let mut b = vec![];
    write(&mut b, v, 0, "", &mut 65536)?;
    Ok(b)
}
pub fn decode(data: &[u8]) -> R<V> {
    let mut r = Reader::new(data)?;
    let v = r.value(0)?;
    r.end()?;
    Ok(v)
}
pub fn put(key: &[u8], value: &[u8], lease: Option<i64>) -> R<Vec<u8>> {
    check(!key.is_empty() && key.len() <= 65535)?;
    size(value.len())?;
    size(7 + key.len() + value.len() + 8 * usize::from(lease.is_some()))?;
    let mut b = Vec::with_capacity(15 + key.len() + value.len());
    b.push(lease.is_some() as u8);
    b.extend((key.len() as u16).to_be_bytes());
    b.extend(key);
    blob(&mut b, value)?;
    if let Some(l) = lease {
        b.extend(l.to_be_bytes())
    }
    size(b.len())?;
    Ok(b)
}
pub fn request(op: BizType, v: &V) -> R<Vec<u8>> {
    let m = v.as_object().ok_or(InvalidFrame)?;
    if op == BizType::KvPut {
        if m.keys()
            .all(|k| matches!(k.as_str(), "key" | "value" | "lease"))
        {
            let bytes = |k: &str| {
                B64.decode(match m.get(k) {
                    None => "",
                    Some(x) => x.as_str().ok_or(InvalidFrame)?,
                })
                .map_err(|_| InvalidFrame)
            };
            let lease = m
                .get("lease")
                .map(|l| {
                    l.as_i64()
                        .or_else(|| l.as_str()?.parse().ok())
                        .ok_or(InvalidFrame)
                })
                .transpose()?;
            return put(&bytes("key")?, &bytes("value")?, lease);
        }
        let mut b = vec![2];
        write(&mut b, v, 0, "", &mut 65536)?;
        return Ok(b);
    }
    encode(v)
}
pub struct PutRef<'a> {
    pub key: &'a [u8],
    pub value: &'a [u8],
    pub lease: Option<i64>,
}
pub fn read_put(data: &[u8]) -> R<PutRef<'_>> {
    let mut r = Reader::new(data)?;
    let flags = r.byte()?;
    check(flags <= 1)?;
    let n = r.u16()?;
    check(n > 0)?;
    let key = r.take(n as usize)?;
    let value = r.blob()?;
    let lease = if flags == 1 {
        Some(r.u64()? as i64)
    } else {
        None
    };
    r.end()?;
    Ok(PutRef { key, value, lease })
}
pub fn read_request(op: BizType, data: &[u8]) -> R<V> {
    let mut r = Reader::new(data)?;
    let v = if op == BizType::KvPut {
        let f = r.byte()?;
        check(f <= 2)?;
        if f == 2 {
            r.value(0)?
        } else {
            let put = read_put(data)?;
            let mut v = json!({"key":B64.encode(put.key),"value":B64.encode(put.value)});
            if let Some(id) = put.lease {
                v["lease"] = V::from(id.to_string())
            }
            return Ok(v);
        }
    } else {
        r.value(0)?
    };
    check(v.is_object())?;
    r.end()?;
    Ok(v)
}
#[repr(u16)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    Ok = 0,
    Cancelled = 1,
    Unknown = 2,
    InvalidArgument = 3,
    DeadlineExceeded = 4,
    NotFound = 5,
    AlreadyExists = 6,
    PermissionDenied = 7,
    ResourceExhausted = 8,
    FailedPrecondition = 9,
    Aborted = 10,
    OutOfRange = 11,
    Unimplemented = 12,
    Internal = 13,
    Unavailable = 14,
    DataLoss = 15,
    Unauthenticated = 16,
}
pub fn response(v: &V) -> R<Vec<u8>> {
    let mut b = vec![];
    if let Some(e) = v.get("error") {
        let code = e["code"].as_u64().ok_or(InvalidFrame)?;
        check((1..=16).contains(&code))?;
        b.extend((code as u16).to_be_bytes());
        blob(&mut b, e["message"].as_str().unwrap_or("").as_bytes())?
    } else {
        b.extend([0, 0]);
        write(
            &mut b,
            v.get("result")
                .filter(|v| v.is_object())
                .ok_or(InvalidFrame)?,
            0,
            "",
            &mut 65536,
        )?
    }
    size(b.len())?;
    Ok(b)
}
pub fn read_response(data: &[u8]) -> R<Reply> {
    let mut r = Reader::new(data)?;
    let code = r.u16()?;
    check(code <= 16)?;
    let result = if code == 0 {
        let result = r.value(0)?;
        check(result.is_object())?;
        Reply::Result(result)
    } else {
        Reply::Error(Error {
            code: code.into(),
            message: std::str::from_utf8(r.blob()?)
                .map_err(|_| InvalidFrame)?
                .into(),
        })
    };
    r.end()?;
    Ok(result)
}
pub fn kv_key(namespace: &str, key: &str) -> R<Vec<u8>> {
    for s in [namespace, key] {
        check(
            !s.starts_with('.')
                && (1..=128).contains(&s.len())
                && s.bytes()
                    .all(|x| x.is_ascii_alphanumeric() || b"_-.".contains(&x)),
        )?
    }
    Ok(format!("/koris/v1/data/{namespace}/kv/{key}").into_bytes())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vectors() {
        for line in include_str!("../vectors.tsv").lines() {
            let (kind, s) = line.split_once(' ').unwrap();
            let b: Vec<_> = s
                .as_bytes()
                .chunks(2)
                .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
                .collect();
            match kind {
                "hello" => {
                    assert_eq!(b, HELLO);
                    assert_eq!(welcome(&negotiate(&b, 42).unwrap()).unwrap(), 42)
                }
                "put" => {
                    assert_eq!(b, put(b"demo/key", b"value", None).unwrap());
                    assert_eq!(
                        request(BizType::KvPut, &read_request(BizType::KvPut, &b).unwrap())
                            .unwrap(),
                        b
                    )
                }
                "badput" => assert!(read_request(BizType::KvPut, &b).is_err()),
                "hint" => {
                    let (id, v) = read_push(&b).unwrap();
                    assert_eq!(v["result"]["batches"], 3);
                    assert_eq!(push(id, &v).unwrap(), b);
                }
                "badpush" => assert!(read_push(&b).is_err()),
                "bad" => assert!(decode(&b).is_err()),
                "range" => assert_eq!(b, encode(&json!({"key":"YQ=="})).unwrap()),
                _ => panic!(),
            }
        }
    }
    #[test]
    fn limits_and_identity() {
        assert!(negotiate(&HELLO, 0).is_err());
        assert_eq!(welcome(&negotiate(&HELLO, 9).unwrap()).unwrap(), 9);
        let mut bad = HELLO;
        bad[1] = 2;
        assert!(negotiate(&bad, 9).is_err());
        let wide = V::Array(vec![V::Null; 65535]);
        assert!(encode(&wide).is_ok());
        assert!(encode(&V::Array(vec![wide])).is_err());
        for n in [LIMIT - 1, LIMIT, LIMIT + 1] {
            let obj = |overhead| serde_json::json!({"result":{"message":"x".repeat(n-overhead)}});
            let reply = response(&obj(11));
            let event = push(1, &obj(18));
            if n > LIMIT {
                assert!(reply.is_err() && event.is_err());
            } else {
                let b = reply.unwrap();
                assert_eq!(b.len(), n);
                let result = read_response(&b).unwrap();
                assert!(!format!("{result:?}").contains("xxx"));
                let b = event.unwrap();
                assert_eq!(b.len(), n);
                assert!(read_push(&b).is_ok());
            }
        }
    }
    #[test]
    fn malformed_reply_and_namespace() {
        for b in [
            &[0, 0, 0][..],
            &[0, 0, 7, 0, 0, 0],
            &[0, 17, 0, 0, 0, 0],
            &[0, 7, 0, 0, 0, 1, 255],
        ] {
            assert!(read_response(b).is_err());
        }
        assert_eq!(
            kv_key("staging", "active-policy").unwrap(),
            b"/koris/v1/data/staging/kv/active-policy"
        );
        for segment in ["", ".", "../prod", "a/b", "a\0", "é"] {
            assert!(kv_key("test", segment).is_err() && kv_key(segment, "a").is_err());
        }
    }
    #[test]
    fn boundaries() {
        let b = put(b"x", &vec![1; LIMIT - 8], None).unwrap();
        assert_eq!(b.len(), LIMIT);
        assert!(put(b"x", &vec![1; LIMIT - 7], None).is_err());
        for n in 0..8 {
            assert!(read_request(BizType::KvPut, &b[..n]).is_err())
        }
        for i in 0..=255 {
            if let Ok(t) = BizType::try_from(i) {
                assert_eq!(BizType::named(t.name()).unwrap(), t)
            }
        }
        assert!(decode(br#"{"op":"kv.put"}"#).is_err());
    }
}

/// OneWay payload. Hints contain no replay cursor and can never advance it.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PushKind {
    Batch = 1,
    Refresh = 2,
    Canceled = 3,
    Failure = 4,
}

pub fn push(id: u64, v: &V) -> R<Vec<u8>> {
    check(id > 0)?;
    let mut out = id.to_be_bytes().to_vec();
    let result = &v["result"];
    if let Some(e) = v.get("error") {
        out.push(PushKind::Failure as u8);
        let code = e["code"].as_u64().ok_or(InvalidFrame)?;
        check((1..=16).contains(&code))?;
        out.extend((code as u16).to_be_bytes());
    } else if result["refresh"] == true {
        out.push(PushKind::Refresh as u8);
        let count = result["batches"].as_u64().ok_or(InvalidFrame)?;
        check(count > 0 && count <= u32::MAX as u64)?;
        out.extend((count as u32).to_be_bytes());
    } else {
        check(result.is_object())?;
        out.push(if result["canceled"] == true {
            PushKind::Canceled
        } else {
            PushKind::Batch
        } as u8);
        write(&mut out, result, 0, "", &mut 65536)?;
    }
    Ok(out)
}
pub fn read_push(data: &[u8]) -> R<(u64, V)> {
    let mut r = Reader::new(data)?;
    let id = r.u64()?;
    check(id > 0)?;
    let tag = r.byte()?;
    let v = match tag {
        1 | 3 => {
            let value = r.value(0)?;
            check(
                value.is_object()
                    && (value["canceled"] == true) == (tag == 3)
                    && value.get("refresh").is_none(),
            )?;
            json!({"result":value})
        }
        2 => {
            let count = u32::from_be_bytes(r.take(4)?.try_into().unwrap());
            check(count > 0)?;
            json!({"result":{"refresh":true,"batches":count}})
        }
        4 => {
            let code = r.u16()?;
            check((1..=16).contains(&code))?;
            json!({"error":{"code":code}})
        }
        _ => return Err(InvalidFrame),
    };
    r.end()?;
    Ok((id, v))
}
