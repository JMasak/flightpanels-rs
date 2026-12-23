// needs LLVM to compile, download from https://github.com/llvm/llvm-project/releases and install, then set env variable LIBCLANG_PATH
// install vjoy 2.2.2.0 and set Number of Buttons in Configuration to 76

use flightpanels_rs::{ComSelection, EngineSelection, Flightpanels, InputState, SettingSelection};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::{thread, time};
#[cfg(windows)]
use vjoy::{ButtonState, Device, VJoy};

#[cfg(windows)]
fn get_button_state(state: bool) -> ButtonState {
    if state {
        ButtonState::Pressed
    } else {
        ButtonState::Released
    }
}

#[cfg(windows)]
fn update_button(device: &mut Device, state: bool, button: u8) {
    _ = device.set_button(button, get_button_state(state));
}

#[cfg(windows)]
fn update_2way_switch(device: &mut Device, state: bool, button1: u8, button2: u8) {
    _ = device.set_button(button1, get_button_state(state));
    _ = device.set_button(button2, get_button_state(!state));
}

#[cfg(windows)]
fn update_3way_switch(
    device: &mut Device,
    state1: bool,
    state2: bool,
    button1: u8,
    button2: u8,
    button3: u8,
) {
    if state1 {
        _ = device.set_button(button1, ButtonState::Pressed);
        _ = device.set_button(button2, ButtonState::Released);
        _ = device.set_button(button3, ButtonState::Released);
    } else if state2 {
        _ = device.set_button(button1, ButtonState::Released);
        _ = device.set_button(button2, ButtonState::Pressed);
        _ = device.set_button(button3, ButtonState::Released);
    } else {
        _ = device.set_button(button1, ButtonState::Released);
        _ = device.set_button(button2, ButtonState::Released);
        _ = device.set_button(button3, ButtonState::Pressed);
    }
}

#[cfg(windows)]
fn set_range(device: &mut Device, buttons: std::ops::Range<i32>, state: bool) {
    for b in buttons {
        if b <= u8::MAX as i32 {
            _ = device.set_button(b as u8, get_button_state(state));
        }
    }
}

#[cfg(windows)]
fn main() {
    // let mut vjoy = VJoy::from_default_dll_location()?;
    // let steps = 8;
    // let step = (i16::MAX / steps) as i32;
    // for count in 1..9 {
    //     let device_1 = vjoy.get_device_state_mut(1)?;
    //     let av = count as i32 * step;
    //     device_1.set_button(count, ButtonState::Pressed)?;
    //     device_1.set_axis(1, av)?;
    //     thread::sleep(time::Duration::from_secs(1));
    //     vjoy.update_all_devices()?;
    // }
    //
    let (tx, rx): (Sender<InputState>, Receiver<InputState>) = channel();
    if let Ok(mut vjoy) = VJoy::from_default_dll_location()
        && let Some(mut fp) = Flightpanels::new()
    {
        fp.set_channel(tx);
        thread::spawn(move || {
            fp.rx_tread();
        });
        loop {
            match rx.recv() {
                Ok(state) => {
                    if let Ok(device) = vjoy.get_device_state_mut(1) {
                        if state.multi_panel_initialized {
                            update_button(device, state.multi_panel_state.ap(), 1);
                            update_button(device, state.multi_panel_state.hdg(), 2);
                            update_button(device, state.multi_panel_state.nav(), 3);
                            update_button(device, state.multi_panel_state.ias(), 4);
                            update_button(device, state.multi_panel_state.alt(), 5);
                            update_button(device, state.multi_panel_state.vs(), 6);
                            update_button(device, state.multi_panel_state.apr(), 7);
                            update_button(device, state.multi_panel_state.rev(), 8);
                            update_button(device, state.multi_panel_state.jog_inc(), 9);
                            update_button(device, state.multi_panel_state.jog_dec(), 10);
                            update_2way_switch(
                                device,
                                state.multi_panel_state.auto_throttle(),
                                11,
                                12,
                            );
                            update_3way_switch(
                                device,
                                state.multi_panel_state.flaps_up(),
                                state.multi_panel_state.flaps_down(),
                                13,
                                14,
                                15,
                            );
                            update_button(device, state.multi_panel_state.pitch_up(), 16);
                            update_button(device, state.multi_panel_state.pitch_down(), 17);
                            set_range(device, 18..23, false);
                            match state.multi_panel_state.selector() {
                                SettingSelection::ALT => update_button(device, true, 18),
                                SettingSelection::VS => update_button(device, true, 19),
                                SettingSelection::IAS => update_button(device, true, 20),
                                SettingSelection::HDG => update_button(device, true, 21),
                                SettingSelection::CRS => update_button(device, true, 22),
                                SettingSelection::Invalid => (),
                            }
                        }
                        if state.radio_panel_initialized {
                            set_range(device, 23..30, false);
                            match state.radio_panel_state.selector1() {
                                ComSelection::COM1 => update_button(device, true, 24),
                                ComSelection::COM2 => update_button(device, true, 25),
                                ComSelection::NAV1 => update_button(device, true, 26),
                                ComSelection::NAV2 => update_button(device, true, 27),
                                ComSelection::ADF => update_button(device, true, 28),
                                ComSelection::DME => update_button(device, true, 29),
                                ComSelection::XPDR => update_button(device, true, 30),
                                ComSelection::Invalid => (),
                            }
                            update_button(device, state.radio_panel_state.coarse_inc1(), 31);
                            update_button(device, state.radio_panel_state.coarse_dec1(), 32);
                            update_button(device, state.radio_panel_state.fine_inc1(), 33);
                            update_button(device, state.radio_panel_state.fine_dec1(), 34);
                            update_button(device, state.radio_panel_state.swap1(), 35);
                            set_range(device, 36..42, false);
                            match state.radio_panel_state.selector2() {
                                ComSelection::COM1 => update_button(device, true, 36),
                                ComSelection::COM2 => update_button(device, true, 37),
                                ComSelection::NAV1 => update_button(device, true, 38),
                                ComSelection::NAV2 => update_button(device, true, 39),
                                ComSelection::ADF => update_button(device, true, 40),
                                ComSelection::DME => update_button(device, true, 41),
                                ComSelection::XPDR => update_button(device, true, 42),
                                ComSelection::Invalid => (),
                            }
                            update_button(device, state.radio_panel_state.coarse_inc2(), 43);
                            update_button(device, state.radio_panel_state.coarse_dec2(), 44);
                            update_button(device, state.radio_panel_state.fine_inc2(), 45);
                            update_button(device, state.radio_panel_state.fine_dec2(), 46);
                            update_button(device, state.radio_panel_state.swap2(), 47);
                        }
                        if state.switch_panel_initialized {
                            set_range(device, 48..52, false);
                            match state.switch_panel_state.engine_selector() {
                                EngineSelection::OFF => update_button(device, true, 48),
                                EngineSelection::RIGHT => update_button(device, true, 49),
                                EngineSelection::LEFT => update_button(device, true, 50),
                                EngineSelection::BOTH => update_button(device, true, 51),
                                EngineSelection::START => update_button(device, true, 52),
                                EngineSelection::Invalid => (),
                            }
                            update_2way_switch(device, state.switch_panel_state.cowl(), 53, 54);
                            update_2way_switch(device, state.switch_panel_state.battery(), 55, 56);
                            update_2way_switch(device, state.switch_panel_state.alt(), 57, 58);
                            update_2way_switch(device, state.switch_panel_state.avionics(), 59, 60);
                            update_2way_switch(
                                device,
                                state.switch_panel_state.fuel_pump(),
                                61,
                                62,
                            );
                            update_2way_switch(device, state.switch_panel_state.de_ice(), 63, 64);
                            update_2way_switch(
                                device,
                                state.switch_panel_state.pitot_heat(),
                                65,
                                66,
                            );
                            update_2way_switch(
                                device,
                                state.switch_panel_state.panel_lights(),
                                67,
                                67,
                            );
                            update_2way_switch(
                                device,
                                state.switch_panel_state.beacon_lights(),
                                69,
                                70,
                            );
                            update_2way_switch(
                                device,
                                state.switch_panel_state.navigation_lights(),
                                71,
                                72,
                            );
                            update_2way_switch(
                                device,
                                state.switch_panel_state.strobe_lights(),
                                73,
                                74,
                            );
                            update_2way_switch(
                                device,
                                state.switch_panel_state.taxi_lights(),
                                75,
                                76,
                            );
                            update_2way_switch(
                                device,
                                state.switch_panel_state.landing_lights(),
                                77,
                                78,
                            );
                            update_3way_switch(
                                device,
                                state.switch_panel_state.gear_up(),
                                state.switch_panel_state.gear_down(),
                                79,
                                80,
                                81,
                            );
                        }
                        if state.fip_initialized {
                            update_button(device, state.fip_state.s1(), 81);
                            update_button(device, state.fip_state.s2(), 82);
                            update_button(device, state.fip_state.s3(), 83);
                            update_button(device, state.fip_state.s4(), 84);
                            update_button(device, state.fip_state.s5(), 85);
                            update_button(device, state.fip_state.s6(), 86);
                            update_button(device, state.fip_state.up(), 87);
                            update_button(device, state.fip_state.down(), 88);
                            update_button(device, state.fip_state.left_encoder_inc(), 89);
                            update_button(device, state.fip_state.left_encoder_dec(), 90);
                            update_button(device, state.fip_state.right_encoder_inc(), 91);
                            update_button(device, state.fip_state.right_encoder_dec(), 92);
                        }
                    }
                    match vjoy.update_all_devices() {
                        Ok(_) => (),
                        Err(e) => {
                            println!("Error updating vjoy devices: {}", e);
                            return;
                        }
                    }
                }
                Err(e) => {
                    println!("Thread receive error: {}", e);
                    return;
                }
            }
        }
    }
}

#[cfg(not(windows))]
fn main() {
    if let Some(mut fp) = Flightpanels::new() {
        loop {
            thread::sleep(time::Duration::from_secs(2));
        }
    }
}
