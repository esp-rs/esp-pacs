#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - FIFO access for the CDC-ACM data IN and OUT endpoints."]
    #[inline(always)]
    pub const fn ep1(self) -> EP1 {
        unsafe { <EP1>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Configuration and control registers for the CDC-ACM FIFOs."]
    #[inline(always)]
    pub const fn ep1_conf(self) -> EP1_CONF {
        unsafe { <EP1_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Interrupt raw status register."]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Interrupt status register."]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Interrupt enable status register."]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Interrupt clear status register."]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - PHY hardware configuration."]
    #[inline(always)]
    pub const fn conf0(self) -> CONF0 {
        unsafe { <CONF0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Registers used for debugging the PHY."]
    #[inline(always)]
    pub const fn test(self) -> TEST {
        unsafe { <TEST>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - JTAG FIFO status and control registers."]
    #[inline(always)]
    pub const fn jfifo_st(self) -> JFIFO_ST {
        unsafe { <JFIFO_ST>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Last received SOF frame index register."]
    #[inline(always)]
    pub const fn fram_num(self) -> FRAM_NUM {
        unsafe { <FRAM_NUM>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Control IN endpoint status information."]
    #[inline(always)]
    pub const fn in_ep0_st(self) -> IN_EP0_ST {
        unsafe { <IN_EP0_ST>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - CDC-ACM IN endpoint status information."]
    #[inline(always)]
    pub const fn in_ep1_st(self) -> IN_EP1_ST {
        unsafe { <IN_EP1_ST>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - CDC-ACM interrupt IN endpoint status information."]
    #[inline(always)]
    pub const fn in_ep2_st(self) -> IN_EP2_ST {
        unsafe { <IN_EP2_ST>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - JTAG IN endpoint status information."]
    #[inline(always)]
    pub const fn in_ep3_st(self) -> IN_EP3_ST {
        unsafe { <IN_EP3_ST>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Control OUT endpoint status information."]
    #[inline(always)]
    pub const fn out_ep0_st(self) -> OUT_EP0_ST {
        unsafe { <OUT_EP0_ST>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - CDC-ACM OUT endpoint status information."]
    #[inline(always)]
    pub const fn out_ep1_st(self) -> OUT_EP1_ST {
        unsafe { <OUT_EP1_ST>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - JTAG OUT endpoint status information."]
    #[inline(always)]
    pub const fn out_ep2_st(self) -> OUT_EP2_ST {
        unsafe { <OUT_EP2_ST>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Clock enable control"]
    #[inline(always)]
    pub const fn misc_conf(self) -> MISC_CONF {
        unsafe { <MISC_CONF>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Memory power control"]
    #[inline(always)]
    pub const fn mem_conf(self) -> MEM_CONF {
        unsafe { <MEM_CONF>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - CDC-ACM chip reset control."]
    #[inline(always)]
    pub const fn chip_rst(self) -> CHIP_RST {
        unsafe { <CHIP_RST>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - W0 of SET_LINE_CODING command."]
    #[inline(always)]
    pub const fn set_line_code_w0(self) -> SET_LINE_CODE_W0 {
        unsafe { <SET_LINE_CODE_W0>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - W1 of SET_LINE_CODING command."]
    #[inline(always)]
    pub const fn set_line_code_w1(self) -> SET_LINE_CODE_W1 {
        unsafe { <SET_LINE_CODE_W1>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - W0 of GET_LINE_CODING command."]
    #[inline(always)]
    pub const fn get_line_code_w0(self) -> GET_LINE_CODE_W0 {
        unsafe { <GET_LINE_CODE_W0>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - W1 of GET_LINE_CODING command."]
    #[inline(always)]
    pub const fn get_line_code_w1(self) -> GET_LINE_CODE_W1 {
        unsafe { <GET_LINE_CODE_W1>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - Configuration registers' value update"]
    #[inline(always)]
    pub const fn config_update(self) -> CONFIG_UPDATE {
        unsafe { <CONFIG_UPDATE>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - Serial AFIFO configure register"]
    #[inline(always)]
    pub const fn ser_afifo_config(self) -> SER_AFIFO_CONFIG {
        unsafe { <SER_AFIFO_CONFIG>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - USB Bus reset status register"]
    #[inline(always)]
    pub const fn bus_reset_st(self) -> BUS_RESET_ST {
        unsafe { <BUS_RESET_ST>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - Reserved."]
    #[inline(always)]
    pub const fn eco_low_48(self) -> ECO_LOW_48 {
        unsafe { <ECO_LOW_48>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - Reserved."]
    #[inline(always)]
    pub const fn eco_high_48(self) -> ECO_HIGH_48 {
        unsafe { <ECO_HIGH_48>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - Reserved."]
    #[inline(always)]
    pub const fn eco_cell_ctrl_48(self) -> ECO_CELL_CTRL_48 {
        unsafe { <ECO_CELL_CTRL_48>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - Reserved."]
    #[inline(always)]
    pub const fn eco_low_apb(self) -> ECO_LOW_APB {
        unsafe { <ECO_LOW_APB>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - Reserved."]
    #[inline(always)]
    pub const fn eco_high_apb(self) -> ECO_HIGH_APB {
        unsafe { <ECO_HIGH_APB>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - Reserved."]
    #[inline(always)]
    pub const fn eco_cell_ctrl_apb(self) -> ECO_CELL_CTRL_APB {
        unsafe { <ECO_CELL_CTRL_APB>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - PPA SRAM Control Register"]
    #[inline(always)]
    pub const fn sram_ctrl(self) -> SRAM_CTRL {
        unsafe { <SRAM_CTRL>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - Date register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
}
#[doc = "FIFO access for the CDC-ACM data IN and OUT endpoints.\n\nRead-write, reset value `0`. Fields: [`R`](ep1::R), [`W`](ep1::W)."]
pub type EP1 = crate::Reg<ep1::EP1_SPEC>;
#[doc = "FIFO access for the CDC-ACM data IN and OUT endpoints."]
pub mod ep1;
#[doc = "Configuration and control registers for the CDC-ACM FIFOs.\n\nRead-write, reset value `0x02`. Fields: [`R`](ep1_conf::R), [`W`](ep1_conf::W)."]
pub type EP1_CONF = crate::Reg<ep1_conf::EP1_CONF_SPEC>;
#[doc = "Configuration and control registers for the CDC-ACM FIFOs."]
pub mod ep1_conf;
#[doc = "Interrupt raw status register.\n\nRead-write, reset value `0x08`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Interrupt raw status register."]
pub mod int_raw;
#[doc = "Interrupt status register.\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Interrupt status register."]
pub mod int_st;
#[doc = "Interrupt enable status register.\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Interrupt enable status register."]
pub mod int_ena;
#[doc = "Interrupt clear status register.\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Interrupt clear status register."]
pub mod int_clr;
#[doc = "PHY hardware configuration.\n\nRead-write, reset value `0x4200`. Fields: [`R`](conf0::R), [`W`](conf0::W)."]
pub type CONF0 = crate::Reg<conf0::CONF0_SPEC>;
#[doc = "PHY hardware configuration."]
pub mod conf0;
#[doc = "Registers used for debugging the PHY.\n\nRead-write, reset value `0x30`. Fields: [`R`](test::R), [`W`](test::W)."]
pub type TEST = crate::Reg<test::TEST_SPEC>;
#[doc = "Registers used for debugging the PHY."]
pub mod test;
#[doc = "JTAG FIFO status and control registers.\n\nRead-write, reset value `0x44`. Fields: [`R`](jfifo_st::R), [`W`](jfifo_st::W)."]
pub type JFIFO_ST = crate::Reg<jfifo_st::JFIFO_ST_SPEC>;
#[doc = "JTAG FIFO status and control registers."]
pub mod jfifo_st;
#[doc = "Last received SOF frame index register.\n\nRead-only, reset value `0`. Fields: [`R`](fram_num::R)."]
pub type FRAM_NUM = crate::Reg<fram_num::FRAM_NUM_SPEC>;
#[doc = "Last received SOF frame index register."]
pub mod fram_num;
#[doc = "Control IN endpoint status information.\n\nRead-only, reset value `0x01`. Fields: [`R`](in_ep0_st::R)."]
pub type IN_EP0_ST = crate::Reg<in_ep0_st::IN_EP0_ST_SPEC>;
#[doc = "Control IN endpoint status information."]
pub mod in_ep0_st;
#[doc = "CDC-ACM IN endpoint status information.\n\nRead-only, reset value `0x01`. Fields: [`R`](in_ep1_st::R)."]
pub type IN_EP1_ST = crate::Reg<in_ep1_st::IN_EP1_ST_SPEC>;
#[doc = "CDC-ACM IN endpoint status information."]
pub mod in_ep1_st;
#[doc = "CDC-ACM interrupt IN endpoint status information.\n\nRead-only, reset value `0x01`. Fields: [`R`](in_ep2_st::R)."]
pub type IN_EP2_ST = crate::Reg<in_ep2_st::IN_EP2_ST_SPEC>;
#[doc = "CDC-ACM interrupt IN endpoint status information."]
pub mod in_ep2_st;
#[doc = "JTAG IN endpoint status information.\n\nRead-only, reset value `0x01`. Fields: [`R`](in_ep3_st::R)."]
pub type IN_EP3_ST = crate::Reg<in_ep3_st::IN_EP3_ST_SPEC>;
#[doc = "JTAG IN endpoint status information."]
pub mod in_ep3_st;
#[doc = "Control OUT endpoint status information.\n\nRead-only, reset value `0`. Fields: [`R`](out_ep0_st::R)."]
pub type OUT_EP0_ST = crate::Reg<out_ep0_st::OUT_EP0_ST_SPEC>;
#[doc = "Control OUT endpoint status information."]
pub mod out_ep0_st;
#[doc = "CDC-ACM OUT endpoint status information.\n\nRead-only, reset value `0`. Fields: [`R`](out_ep1_st::R)."]
pub type OUT_EP1_ST = crate::Reg<out_ep1_st::OUT_EP1_ST_SPEC>;
#[doc = "CDC-ACM OUT endpoint status information."]
pub mod out_ep1_st;
#[doc = "JTAG OUT endpoint status information.\n\nRead-only, reset value `0`. Fields: [`R`](out_ep2_st::R)."]
pub type OUT_EP2_ST = crate::Reg<out_ep2_st::OUT_EP2_ST_SPEC>;
#[doc = "JTAG OUT endpoint status information."]
pub mod out_ep2_st;
#[doc = "Clock enable control\n\nRead-write, reset value `0`. Fields: [`R`](misc_conf::R), [`W`](misc_conf::W)."]
pub type MISC_CONF = crate::Reg<misc_conf::MISC_CONF_SPEC>;
#[doc = "Clock enable control"]
pub mod misc_conf;
#[doc = "Memory power control\n\nRead-write, reset value `0x02`. Fields: [`R`](mem_conf::R), [`W`](mem_conf::W)."]
pub type MEM_CONF = crate::Reg<mem_conf::MEM_CONF_SPEC>;
#[doc = "Memory power control"]
pub mod mem_conf;
#[doc = "CDC-ACM chip reset control.\n\nRead-write, reset value `0`. Fields: [`R`](chip_rst::R), [`W`](chip_rst::W)."]
pub type CHIP_RST = crate::Reg<chip_rst::CHIP_RST_SPEC>;
#[doc = "CDC-ACM chip reset control."]
pub mod chip_rst;
#[doc = "W0 of SET_LINE_CODING command.\n\nRead-only, reset value `0`. Fields: [`R`](set_line_code_w0::R)."]
pub type SET_LINE_CODE_W0 = crate::Reg<set_line_code_w0::SET_LINE_CODE_W0_SPEC>;
#[doc = "W0 of SET_LINE_CODING command."]
pub mod set_line_code_w0;
#[doc = "W1 of SET_LINE_CODING command.\n\nRead-only, reset value `0`. Fields: [`R`](set_line_code_w1::R)."]
pub type SET_LINE_CODE_W1 = crate::Reg<set_line_code_w1::SET_LINE_CODE_W1_SPEC>;
#[doc = "W1 of SET_LINE_CODING command."]
pub mod set_line_code_w1;
#[doc = "W0 of GET_LINE_CODING command.\n\nRead-write, reset value `0`. Fields: [`R`](get_line_code_w0::R), [`W`](get_line_code_w0::W)."]
pub type GET_LINE_CODE_W0 = crate::Reg<get_line_code_w0::GET_LINE_CODE_W0_SPEC>;
#[doc = "W0 of GET_LINE_CODING command."]
pub mod get_line_code_w0;
#[doc = "W1 of GET_LINE_CODING command.\n\nRead-write, reset value `0`. Fields: [`R`](get_line_code_w1::R), [`W`](get_line_code_w1::W)."]
pub type GET_LINE_CODE_W1 = crate::Reg<get_line_code_w1::GET_LINE_CODE_W1_SPEC>;
#[doc = "W1 of GET_LINE_CODING command."]
pub mod get_line_code_w1;
#[doc = "Configuration registers' value update\n\nWrite-only, reset value `0`. Fields: [`W`](config_update::W)."]
pub type CONFIG_UPDATE = crate::Reg<config_update::CONFIG_UPDATE_SPEC>;
#[doc = "Configuration registers' value update"]
pub mod config_update;
#[doc = "Serial AFIFO configure register\n\nRead-write, reset value `0x10`. Fields: [`R`](ser_afifo_config::R), [`W`](ser_afifo_config::W)."]
pub type SER_AFIFO_CONFIG = crate::Reg<ser_afifo_config::SER_AFIFO_CONFIG_SPEC>;
#[doc = "Serial AFIFO configure register"]
pub mod ser_afifo_config;
#[doc = "USB Bus reset status register\n\nRead-only, reset value `0x01`. Fields: [`R`](bus_reset_st::R)."]
pub type BUS_RESET_ST = crate::Reg<bus_reset_st::BUS_RESET_ST_SPEC>;
#[doc = "USB Bus reset status register"]
pub mod bus_reset_st;
#[doc = "Reserved.\n\nRead-write, reset value `0`. Fields: [`R`](eco_low_48::R), [`W`](eco_low_48::W)."]
pub type ECO_LOW_48 = crate::Reg<eco_low_48::ECO_LOW_48_SPEC>;
#[doc = "Reserved."]
pub mod eco_low_48;
#[doc = "Reserved.\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](eco_high_48::R), [`W`](eco_high_48::W)."]
pub type ECO_HIGH_48 = crate::Reg<eco_high_48::ECO_HIGH_48_SPEC>;
#[doc = "Reserved."]
pub mod eco_high_48;
#[doc = "Reserved.\n\nRead-write, reset value `0`. Fields: [`R`](eco_cell_ctrl_48::R), [`W`](eco_cell_ctrl_48::W)."]
pub type ECO_CELL_CTRL_48 = crate::Reg<eco_cell_ctrl_48::ECO_CELL_CTRL_48_SPEC>;
#[doc = "Reserved."]
pub mod eco_cell_ctrl_48;
#[doc = "Reserved.\n\nRead-write, reset value `0`. Fields: [`R`](eco_low_apb::R), [`W`](eco_low_apb::W)."]
pub type ECO_LOW_APB = crate::Reg<eco_low_apb::ECO_LOW_APB_SPEC>;
#[doc = "Reserved."]
pub mod eco_low_apb;
#[doc = "Reserved.\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](eco_high_apb::R), [`W`](eco_high_apb::W)."]
pub type ECO_HIGH_APB = crate::Reg<eco_high_apb::ECO_HIGH_APB_SPEC>;
#[doc = "Reserved."]
pub mod eco_high_apb;
#[doc = "Reserved.\n\nRead-write, reset value `0`. Fields: [`R`](eco_cell_ctrl_apb::R), [`W`](eco_cell_ctrl_apb::W)."]
pub type ECO_CELL_CTRL_APB = crate::Reg<eco_cell_ctrl_apb::ECO_CELL_CTRL_APB_SPEC>;
#[doc = "Reserved."]
pub mod eco_cell_ctrl_apb;
#[doc = "PPA SRAM Control Register\n\nRead-write, reset value `0x1320`. Fields: [`R`](sram_ctrl::R), [`W`](sram_ctrl::W)."]
pub type SRAM_CTRL = crate::Reg<sram_ctrl::SRAM_CTRL_SPEC>;
#[doc = "PPA SRAM Control Register"]
pub mod sram_ctrl;
#[doc = "Date register\n\nRead-write, reset value `0x0211_2010`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Date register"]
pub mod date;
