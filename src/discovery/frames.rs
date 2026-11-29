//! Minimal untagged Ethernet ARP and IPv6 ND codec. Strict reply correlation;
//! unsupported encapsulation/options are not interpreted as presence.
use std::net::IpAddr;

use crate::hosts::MacAddress;

use super::ActiveRequest;

fn checksum(source: &[u8; 16], destination: &[u8; 16], payload: &[u8]) -> u16 {
    let mut sum = 58_u32 + payload.len() as u32;
    for bytes in [source.as_slice(), destination.as_slice(), payload] {
        for word in bytes.chunks(2) {
            sum += u32::from(u16::from_be_bytes([word[0], *word.get(1).unwrap_or(&0)]));
        }
    }
    while sum >> 16 != 0 {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    !(sum as u16)
}

fn ethernet(destination: [u8; 6], source: [u8; 6], kind: u16) -> Vec<u8> {
    let mut frame = Vec::with_capacity(86);
    frame.extend_from_slice(&destination);
    frame.extend_from_slice(&source);
    frame.extend_from_slice(&kind.to_be_bytes());
    frame
}

pub(super) fn solicitation(request: ActiveRequest) -> Option<Vec<u8>> {
    let mac = request.mac().octets();
    match (request.source().ip, request.destination().ip) {
        (IpAddr::V4(source), IpAddr::V4(target)) => {
            let mut frame = ethernet([255; 6], mac, 0x0806);
            frame.extend_from_slice(&[0, 1, 8, 0, 6, 4, 0, 1]);
            frame.extend_from_slice(&mac);
            frame.extend_from_slice(&source.octets());
            frame.extend_from_slice(&[0; 6]);
            frame.extend_from_slice(&target.octets());
            frame.resize(60, 0);
            Some(frame)
        }
        (IpAddr::V6(source), IpAddr::V6(target)) => {
            let target = target.octets();
            let source = source.octets();
            let mut destination = [0; 16];
            destination[0] = 0xff;
            destination[1] = 0x02;
            destination[11] = 1;
            destination[12] = 0xff;
            destination[13..].copy_from_slice(&target[13..]);
            let mut frame = ethernet(
                [0x33, 0x33, 0xff, target[13], target[14], target[15]],
                mac,
                0x86dd,
            );
            frame.extend_from_slice(&[0x60, 0, 0, 0, 0, 32, 58, 255]);
            frame.extend_from_slice(&source);
            frame.extend_from_slice(&destination);
            let mut message = [0; 32];
            message[0] = 135;
            message[8..24].copy_from_slice(&target);
            message[24..26].copy_from_slice(&[1, 1]);
            message[26..].copy_from_slice(&mac);
            let check = checksum(&source, &destination, &message);
            message[2..4].copy_from_slice(&check.to_be_bytes());
            frame.extend_from_slice(&message);
            Some(frame)
        }
        _ => None,
    }
}

pub(super) fn reply(request: ActiveRequest, frame: &[u8]) -> Option<MacAddress> {
    let local = request.mac().octets();
    if frame.get(..6)? != local {
        return None;
    }
    let sender = MacAddress::new(frame.get(6..12)?.try_into().ok()?)?;
    if sender == request.mac() {
        return None;
    }
    match (request.source().ip, request.destination().ip) {
        (IpAddr::V4(source), IpAddr::V4(target)) => {
            if frame.get(12..22)? != [8, 6, 0, 1, 8, 0, 6, 4, 0, 2]
                || frame.get(22..28)? != sender.octets()
                || frame.get(28..32)? != target.octets()
                || frame.get(32..38)? != local
                || frame.get(38..42)? != source.octets()
            {
                return None;
            }
            Some(sender)
        }
        (IpAddr::V6(source), IpAddr::V6(target)) => {
            if frame.get(12..14)? != [0x86, 0xdd]
                || *frame.get(14)? >> 4 != 6
                || frame.get(20..22)? != [58, 255]
            {
                return None;
            }
            let len = u16::from_be_bytes(frame.get(18..20)?.try_into().ok()?) as usize;
            let from: [u8; 16] = frame.get(22..38)?.try_into().ok()?;
            let to: [u8; 16] = frame.get(38..54)?.try_into().ok()?;
            // Conservative direct-node evidence: proxy advertisements with a
            // different source are not accepted. Same-source proxy is possible.
            if from != target.octets() || to != source.octets() {
                return None;
            }
            let message = frame.get(54..54 + len)?;
            if message.len() < 24
                || message[..2] != [136, 0]
                || message[4] & 0x40 == 0
                || message[8..24] != target.octets()
                || checksum(&from, &to, message) != 0
            {
                return None;
            }
            let mut options = &message[24..];
            let mut link = None;
            while !options.is_empty() {
                let size = usize::from(*options.get(1)?) * 8;
                if size == 0 || size > options.len() {
                    return None;
                }
                if options[0] == 2 {
                    if size != 8 || link.is_some() {
                        return None;
                    }
                    link = MacAddress::new(options[2..8].try_into().ok()?);
                    link?;
                }
                options = &options[size..];
            }
            (link == Some(sender)).then_some(sender)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::net::{Ipv4Addr, Ipv6Addr};

    use crate::discovery::{Adapter, AdapterAddress, AdapterKey, RouteContext, ScopedIp};

    use super::*;

    fn request(source: IpAddr, destination: IpAddr) -> Option<ActiveRequest> {
        let source = ScopedIp {
            ip: source,
            scope_id: 0,
        };
        let destination = ScopedIp {
            ip: destination,
            scope_id: 0,
        };
        let adapter = Adapter {
            key: AdapterKey {
                compartment: 1,
                luid: 1,
            },
            system_name: String::new(),
            friendly_name: String::new(),
            description: String::new(),
            ipv4_index: 3,
            ipv6_index: 3,
            if_type: 6,
            oper_status: 1,
            mtu: 1500,
            transmit_bps: 0,
            receive_bps: 0,
            physical_address: vec![0, 1, 2, 3, 4, 5],
            addresses: vec![AdapterAddress {
                address: source,
                prefix_len: if source.ip.is_ipv4() { 24 } else { 64 },
            }],
            gateways: vec![],
        };
        let route = RouteContext {
            adapter: adapter.key,
            interface_index: 3,
            source,
            destination,
            next_hop: None,
            route_metric: 1,
        };
        ActiveRequest::new(
            &adapter,
            route,
            &HashSet::from([destination.ip]),
            &HashSet::new(),
        )
        .ok()
    }

    #[test]
    fn arp_correlates_both_addresses_and_rejects_truncation() -> Result<(), &'static str> {
        let source = Ipv4Addr::new(192, 0, 2, 20);
        let target = Ipv4Addr::new(192, 0, 2, 10);
        let req = request(source.into(), target.into()).ok_or("invalid test request")?;
        let local = req.mac().octets();
        let remote = [0, 7, 8, 9, 10, 11];
        let sent = solicitation(req).ok_or("missing solicitation")?;
        assert_eq!(sent.len(), 60);
        assert_eq!(&sent[38..42], &target.octets());
        let mut received = ethernet(local, remote, 0x0806);
        received.extend_from_slice(&[0, 1, 8, 0, 6, 4, 0, 2]);
        received.extend_from_slice(&remote);
        received.extend_from_slice(&target.octets());
        received.extend_from_slice(&local);
        received.extend_from_slice(&source.octets());
        assert_eq!(reply(req, &received), MacAddress::new(remote));
        for len in 0..received.len() {
            assert_eq!(reply(req, &received[..len]), None);
        }
        received[31] ^= 1;
        assert_eq!(reply(req, &received), None);
        Ok(())
    }

    #[test]
    fn ndp_checks_checksum_hop_limit_and_solicited_target() -> Result<(), &'static str> {
        let source = Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 20);
        let target = Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 10);
        let req = request(source.into(), target.into()).ok_or("invalid test request")?;
        let sent = solicitation(req).ok_or("missing solicitation")?;
        assert_eq!(sent.len(), 86);
        assert_eq!(sent[54], 135);
        let local = req.mac().octets();
        let remote = [0, 7, 8, 9, 10, 11];
        let mut received = ethernet(local, remote, 0x86dd);
        received.extend_from_slice(&[0x60, 0, 0, 0, 0, 32, 58, 255]);
        received.extend_from_slice(&target.octets());
        received.extend_from_slice(&source.octets());
        let mut msg = [0; 32];
        msg[0] = 136;
        msg[4] = 0x40;
        msg[8..24].copy_from_slice(&target.octets());
        msg[24..26].copy_from_slice(&[2, 1]);
        msg[26..].copy_from_slice(&remote);
        let sum = checksum(&target.octets(), &source.octets(), &msg);
        msg[2..4].copy_from_slice(&sum.to_be_bytes());
        received.extend_from_slice(&msg);
        assert_eq!(reply(req, &received), MacAddress::new(remote));
        received[21] = 64;
        assert_eq!(reply(req, &received), None);
        received[21] = 255;
        received[56] ^= 1;
        assert_eq!(reply(req, &received), None);
        Ok(())
    }
}
