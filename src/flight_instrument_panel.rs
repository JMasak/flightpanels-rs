use bitfield_struct::bitfield;
use hidapi::HidApi;
use std::sync::mpsc::{Receiver, Sender};
use std::thread;
use std::time::Duration;
use rusb::{Context, Device, DeviceHandle, UsbContext};

const ID: (u16, u16) = (0x06A3, 0xA2AE);
const LOGO: &[u8] = include_bytes!("../assets/logo.bin");
const INTERFACE: u8 = 1;
const ENDPOINT_IN: u8 = 0x81;
const ENDPOINT_OUT: u8 = 0x02;
const HEADER_BYTES: usize = 44;
const HEADER_ID_LED: u32 = 24;
const HEADER_ID_IMAGE: u32 = 6;
const IMAGE_WIDTH: usize = 320;
const IMAGE_HEIGHT: usize = 240;
const BYTES_PER_PIXEL: usize = 3;
const IMAGE_BYTES: usize = IMAGE_WIDTH * IMAGE_HEIGHT * BYTES_PER_PIXEL;
const TIMEOUT: Duration = Duration::from_millis(100);

pub struct FlightInstrumentPanel {}

pub enum FIP_Header {
    WriteImage((u32, u32, u32)),    // page, image_id, image_bytes
    SetLed((u32, u32, bool))        // page, led_id, state
}

impl FlightInstrumentPanel {
    pub fn receive(
        api: &HidApi,
        tx: Sender<crate::InputData>,
        _rx: Receiver<OutputCommands>,
    ) -> Result<&'static str, &'static str> {
        if let Ok(device) = api.open(ID.0, ID.1) {
            let handle = FlightInstrumentPanel::get_interface();
            thread::spawn(move || {
                let mut input_buffer = [0u8; 2];
                FlightInstrumentPanel::set_image(&handle, 0, 0, LOGO);
                FlightInstrumentPanel::set_led(&handle, 0, 1, true);
                loop {
                    match device.read_timeout(&mut input_buffer, 250) {
                        Ok(_) => {
                            tx.send(crate::InputData::FIPInputData(
                                FlightInstrumentPanelInputs::from(u16::from_le_bytes(
                                    input_buffer[0..2]
                                        .try_into()
                                        .expect("incorrect input length"),
                                )),
                            ))
                            .expect("could not send");
                        }
                        Err(e) => {
                            println!("Error reading FIP: {}", e);
                        }
                    }
                }
            });
            return Ok("super");
        } else {
            return Err("Could not open FIP device");
        }
    }

    fn get_interface() -> Option<DeviceHandle<Context>> {
        if let Ok(context) = rusb::Context::new() {
            if let Ok(devices) = context.devices() {
                for device in devices.iter() {
                    if let Ok(descriptor) = device.device_descriptor() {
                        if descriptor.vendor_id() == ID.0 && descriptor.product_id() == ID.1 {
                            if let Ok(handle) = device.open() {
                                if handle.claim_interface(INTERFACE).is_ok() {
                                    return Some(handle);
                                }
                            }
                        }
                    }
                }
            }
        }
        None
    }

    fn set_led(handle: &Option<DeviceHandle<Context>>, page: u32, led_id: u32, state: bool) {
        if let Some(handle) = handle {
            let mut response = [0; HEADER_BYTES];
            FlightInstrumentPanel::write_all(&handle, ENDPOINT_OUT, &FIP_Header::set_led_for_page(page, led_id, state).as_bytes());
            FlightInstrumentPanel::read_exact(&handle, ENDPOINT_IN, &mut response);
            let response_bytes = u32::from_le_bytes(response[8..12].try_into().expect("invalid response size")) as usize;
            FlightInstrumentPanel::drain_response(&handle, response_bytes);
        }
    }

    fn set_image(handle: &Option<DeviceHandle<Context>>, page: u32, image_id: u32, pixels: &[u8]) {
        if let Some(handle) = handle {
            let mut response = [0; HEADER_BYTES];
            FlightInstrumentPanel::write_all(&handle, ENDPOINT_OUT, &FIP_Header::set_image_for_page(page, image_id, IMAGE_BYTES as u32).as_bytes());
            FlightInstrumentPanel::write_all(&handle, ENDPOINT_OUT, pixels);
            FlightInstrumentPanel::read_exact(&handle, ENDPOINT_IN, &mut response);
            let response_bytes = u32::from_le_bytes(response[8..12].try_into().expect("invalid response size")) as usize;
            FlightInstrumentPanel::drain_response(&handle, response_bytes);
        }
    }

    fn write_all<T: UsbContext>(
        handle: &DeviceHandle<T>,
        endpoint: u8,
        mut bytes: &[u8],
    ) -> rusb::Result<()> {
        while !bytes.is_empty() {
            let written = handle.write_bulk(endpoint, bytes, TIMEOUT)?;
            if written == 0 {
                return Err(rusb::Error::Io);
            }
            bytes = &bytes[written..];
        }
        Ok(())
    }

    fn read_exact<T: UsbContext>(
        handle: &DeviceHandle<T>,
        endpoint: u8,
        mut bytes: &mut [u8],
    ) -> rusb::Result<()> {
        while !bytes.is_empty() {
            let read = handle.read_bulk(endpoint, bytes, TIMEOUT)?;
            if read == 0 {
                return Err(rusb::Error::Io);
            }
            bytes = &mut bytes[read..];
        }
        Ok(())
    }

    fn drain_response<T: UsbContext>(
        handle: &DeviceHandle<T>,
        mut remaining: usize,
    ) -> rusb::Result<()> {
        let mut buffer = [0; 1024];
        while remaining > 0 {
            let count = remaining.min(buffer.len());
            FlightInstrumentPanel::read_exact(handle, ENDPOINT_IN, &mut buffer[..count])?;
            remaining -= count;
        }
        Ok(())
    }
}

impl FIP_Header {
    pub fn as_bytes(&self) -> [u8; HEADER_BYTES] {
        let mut header = [0; HEADER_BYTES];
        header[7] = 1;
        match self {
            FIP_Header::SetLed((page, id, state)) => {
                let statecode: u32 = match state {
                    true => 1,
                    false => 0
                };
                header[20..24].copy_from_slice(&HEADER_ID_LED.to_be_bytes());
                header[24..28].copy_from_slice(&page.to_be_bytes());
                header[28..32].copy_from_slice(&id.to_be_bytes());
                header[32..36].copy_from_slice(&statecode.to_be_bytes());
            },
            FIP_Header::WriteImage((page, id, len)) => {
                header[8..12].copy_from_slice(&len.to_be_bytes());
                header[20..24].copy_from_slice(&HEADER_ID_IMAGE.to_be_bytes());
                header[24..28].copy_from_slice(&page.to_be_bytes());
                header[28..32].copy_from_slice(&id.to_be_bytes());
            }
        }
        header
    }

    pub fn set_led(led_id: u32) -> Self {
        FIP_Header::SetLed((0, led_id, true))
    }

    pub fn reset_led(led_id: u32) -> Self {
        FIP_Header::SetLed((0, led_id, false))
    }

    pub fn set_image() -> Self {
        FIP_Header::WriteImage((0, 0, IMAGE_BYTES as u32))
    }

    pub fn set_led_for_page(page: u32, led_id: u32, state: bool) -> Self {
        FIP_Header::SetLed((page, led_id, state))
    }

    pub fn set_image_for_page(page: u32, image_id: u32, length: u32) -> Self {
        FIP_Header::WriteImage((page, image_id, length))
    }
}

#[bitfield(u16)]
#[derive(PartialEq, Eq)]
pub struct FlightInstrumentPanelInputs {
    pub s1: bool,
    pub s2: bool,
    pub s3: bool,
    pub s4: bool,
    pub s5: bool,
    pub s6: bool,
    pub left_encoder_dec: bool,
    pub left_encoder_inc: bool,
    pub up: bool,
    pub down: bool,
    pub right_encoder_dec: bool,
    pub right_encoder_inc: bool,
    #[bits(4)]
    _pad: u16,
}

pub enum OutputCommands {}

/*
Wireshark recording of setting LEDS:

USB URB
[Source: host]
[Destination: 2.5.2]
USBPcap pseudoheader length: 27
IRP ID: 0xffffa08a070f1250
IRP USBD_STATUS: USBD_STATUS_SUCCESS (0x00000000)
URB Function: URB_FUNCTION_BULK_OR_INTERRUPT_TRANSFER (0x0009)
IRP information: 0x00, Direction: FDO -> PDO
URB bus id: 2
Device address: 5
Endpoint: 0x02, Direction: OUT
URB transfer type: URB_BULK (0x03)
Packet Data Length: 44
[bInterfaceClass: Vendor Specific (0xff)]

Leftover Capture Data: 0000000000000001000000000000000000000000000000180000000300000000000000010000000000000000   - set led 0 -> 1
Leftover Capture Data: 0000000000000001000000000000000000000000000000180000000300000001000000010000000000000000   - set led 1 -> 1 (S1)
Leftover Capture Data: 0000000000000001000000000000000000000000000000180000000300000002000000010000000000000000   - set led 2 -> 1 (S2)
Leftover Capture Data: 0000000000000001000000000000000000000000000000180000000300000003000000010000000000000000
Leftover Capture Data: 0000000000000001000000000000000000000000000000180000000300000004000000010000000000000000
Leftover Capture Data: 0000000000000001000000000000000000000000000000180000000300000005000000010000000000000000
Leftover Capture Data: 0000000000000001000000000000000000000000000000180000000300000006000000010000000000000000   - set led 6 -> 1 (S6)
Leftover Capture Data: 0000000000000001000000000000000000000000000000180000000300000007000000010000000000000000   - set led 7 -> 1 (UP_ARROW)
Leftover Capture Data: 0000000000000001000000000000000000000000000000180000000400000008000000010000000000000000   - set led 8 -> 1 (DOWN_ARROW)
Leftover Capture Data: 0000000000000001000000000000000000000000000000180000000300000000000000000000000000000000   - set led 0 -> 0
Leftover Capture Data: 0000000000000001000000000000000000000000000000180000000300000001000000000000000000000000   - set led 1 -> 0 (S1)
Leftover Capture Data: 0000000000000001000000000000000000000000000000180000000300000002000000000000000000000000
Leftover Capture Data: 0000000000000001000000000000000000000000000000180000000300000003000000000000000000000000
Leftover Capture Data: 0000000000000001000000000000000000000000000000180000000300000004000000000000000000000000
Leftover Capture Data: 0000000000000001000000000000000000000000000000180000000300000005000000000000000000000000
Leftover Capture Data: 0000000000000001000000000000000000000000000000180000000300000006000000000000000000000000   - set led 6 -> 0 (S6)
Leftover Capture Data: 0000000000000001000000000000000000000000000000180000000300000007000000000000000000000000   - set led 7 -> 0 (UP_ARROW)
Leftover Capture Data: 0000000000000001000000000000000000000000000000180000000400000008000000000000000000000000   - set led 8 -> 0 (DOWN_ARROW)

*/
