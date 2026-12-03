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
    #[doc = "0x00 - DEVICE_CTRL register controls the transfer properties and disposition of controllers capabilities."]
    #[inline(always)]
    pub const fn device_ctrl(self) -> DEVICE_CTRL {
        unsafe { <DEVICE_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x1c - In-Band Interrupt Status Threshold Value . Every In Band Interrupt received by I3C controller generates an IBI status. This field controls the number of IBI status entries in the IBI buffer that trigger the IBI_STATUS_THLD_STAT interrupt."]
    #[inline(always)]
    pub const fn buffer_thld_ctrl(self) -> BUFFER_THLD_CTRL {
        unsafe { <BUFFER_THLD_CTRL>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - NA"]
    #[inline(always)]
    pub const fn data_buffer_thld_ctrl(self) -> DATA_BUFFER_THLD_CTRL {
        unsafe { <DATA_BUFFER_THLD_CTRL>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - NA"]
    #[inline(always)]
    pub const fn ibi_notify_ctrl(self) -> IBI_NOTIFY_CTRL {
        unsafe { <IBI_NOTIFY_CTRL>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - NA"]
    #[inline(always)]
    pub const fn ibi_sir_req_payload(self) -> IBI_SIR_REQ_PAYLOAD {
        unsafe { <IBI_SIR_REQ_PAYLOAD>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - NA"]
    #[inline(always)]
    pub const fn ibi_sir_req_reject(self) -> IBI_SIR_REQ_REJECT {
        unsafe { <IBI_SIR_REQ_REJECT>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - NA"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - NA"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - NA"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - The Interrupt status will be updated in INTR_STATUS register if corresponding Status Enable bit set."]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x44 - NA"]
    #[inline(always)]
    pub const fn reset_ctrl(self) -> RESET_CTRL {
        unsafe { <RESET_CTRL>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - BUFFER_STATUS_LEVEL reflects the status level of Buffers in the controller."]
    #[inline(always)]
    pub const fn buffer_status_level(self) -> BUFFER_STATUS_LEVEL {
        unsafe { <BUFFER_STATUS_LEVEL>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - DATA_BUFFER_STATUS_LEVEL reflects the status level of the Buffers in the controller."]
    #[inline(always)]
    pub const fn data_buffer_status_level(self) -> DATA_BUFFER_STATUS_LEVEL {
        unsafe { <DATA_BUFFER_STATUS_LEVEL>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - NA"]
    #[inline(always)]
    pub const fn present_state0(self) -> PRESENT_STATE0 {
        unsafe { <PRESENT_STATE0>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - NA"]
    #[inline(always)]
    pub const fn present_state1(self) -> PRESENT_STATE1 {
        unsafe { <PRESENT_STATE1>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Pointer for Device Address Table"]
    #[inline(always)]
    pub const fn device_table(self) -> DEVICE_TABLE {
        unsafe { <DEVICE_TABLE>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - NA"]
    #[inline(always)]
    pub const fn time_out_value(self) -> TIME_OUT_VALUE {
        unsafe { <TIME_OUT_VALUE>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - NA"]
    #[inline(always)]
    pub const fn scl_i3c_mst_od_time(self) -> SCL_I3C_MST_OD_TIME {
        unsafe { <SCL_I3C_MST_OD_TIME>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - NA"]
    #[inline(always)]
    pub const fn scl_i3c_mst_pp_time(self) -> SCL_I3C_MST_PP_TIME {
        unsafe { <SCL_I3C_MST_PP_TIME>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - NA"]
    #[inline(always)]
    pub const fn scl_i2c_fm_time(self) -> SCL_I2C_FM_TIME {
        unsafe { <SCL_I2C_FM_TIME>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - NA"]
    #[inline(always)]
    pub const fn scl_i2c_fmp_time(self) -> SCL_I2C_FMP_TIME {
        unsafe { <SCL_I2C_FMP_TIME>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - NA"]
    #[inline(always)]
    pub const fn scl_ext_low_time(self) -> SCL_EXT_LOW_TIME {
        unsafe { <SCL_EXT_LOW_TIME>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - NA"]
    #[inline(always)]
    pub const fn sda_sample_time(self) -> SDA_SAMPLE_TIME {
        unsafe { <SDA_SAMPLE_TIME>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - NA"]
    #[inline(always)]
    pub const fn sda_hold_time(self) -> SDA_HOLD_TIME {
        unsafe { <SDA_HOLD_TIME>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - NA"]
    #[inline(always)]
    pub const fn scl_start_hold(self) -> SCL_START_HOLD {
        unsafe { <SCL_START_HOLD>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - NA"]
    #[inline(always)]
    pub const fn scl_rstart_setup(self) -> SCL_RSTART_SETUP {
        unsafe { <SCL_RSTART_SETUP>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - NA"]
    #[inline(always)]
    pub const fn scl_stop_hold(self) -> SCL_STOP_HOLD {
        unsafe { <SCL_STOP_HOLD>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - NA"]
    #[inline(always)]
    pub const fn scl_stop_setup(self) -> SCL_STOP_SETUP {
        unsafe { <SCL_STOP_SETUP>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x90 - NA"]
    #[inline(always)]
    pub const fn bus_free_time(self) -> BUS_FREE_TIME {
        unsafe { <BUS_FREE_TIME>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - NA"]
    #[inline(always)]
    pub const fn scl_termn_t_ext_low_time(self) -> SCL_TERMN_T_EXT_LOW_TIME {
        unsafe { <SCL_TERMN_T_EXT_LOW_TIME>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0xa0 - NA"]
    #[inline(always)]
    pub const fn ver_id(self) -> VER_ID {
        unsafe { <VER_ID>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - NA"]
    #[inline(always)]
    pub const fn ver_type(self) -> VER_TYPE {
        unsafe { <VER_TYPE>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xac - NA"]
    #[inline(always)]
    pub const fn fpga_debug_probe(self) -> FPGA_DEBUG_PROBE {
        unsafe { <FPGA_DEBUG_PROBE>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - NA"]
    #[inline(always)]
    pub const fn rnd_eco_cs(self) -> RND_ECO_CS {
        unsafe { <RND_ECO_CS>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - NA"]
    #[inline(always)]
    pub const fn rnd_eco_low(self) -> RND_ECO_LOW {
        unsafe { <RND_ECO_LOW>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - NA"]
    #[inline(always)]
    pub const fn rnd_eco_high(self) -> RND_ECO_HIGH {
        unsafe { <RND_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
}
#[doc = "DEVICE_CTRL register controls the transfer properties and disposition of controllers capabilities.\n\nRead-write, reset value `0x1020`. Fields: [`R`](device_ctrl::R), [`W`](device_ctrl::W)."]
pub type DEVICE_CTRL = crate::Reg<device_ctrl::DEVICE_CTRL_SPEC>;
#[doc = "DEVICE_CTRL register controls the transfer properties and disposition of controllers capabilities."]
pub mod device_ctrl;
#[doc = "In-Band Interrupt Status Threshold Value . Every In Band Interrupt received by I3C controller generates an IBI status. This field controls the number of IBI status entries in the IBI buffer that trigger the IBI_STATUS_THLD_STAT interrupt.\n\nRead-write, reset value `0x0004_1041`. Fields: [`R`](buffer_thld_ctrl::R), [`W`](buffer_thld_ctrl::W)."]
pub type BUFFER_THLD_CTRL = crate::Reg<buffer_thld_ctrl::BUFFER_THLD_CTRL_SPEC>;
#[doc = "In-Band Interrupt Status Threshold Value . Every In Band Interrupt received by I3C controller generates an IBI status. This field controls the number of IBI status entries in the IBI buffer that trigger the IBI_STATUS_THLD_STAT interrupt."]
pub mod buffer_thld_ctrl;
#[doc = "NA\n\nRead-write, reset value `0x09`. Fields: [`R`](data_buffer_thld_ctrl::R), [`W`](data_buffer_thld_ctrl::W)."]
pub type DATA_BUFFER_THLD_CTRL = crate::Reg<data_buffer_thld_ctrl::DATA_BUFFER_THLD_CTRL_SPEC>;
#[doc = "NA"]
pub mod data_buffer_thld_ctrl;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](ibi_notify_ctrl::R), [`W`](ibi_notify_ctrl::W)."]
pub type IBI_NOTIFY_CTRL = crate::Reg<ibi_notify_ctrl::IBI_NOTIFY_CTRL_SPEC>;
#[doc = "NA"]
pub mod ibi_notify_ctrl;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](ibi_sir_req_payload::R), [`W`](ibi_sir_req_payload::W)."]
pub type IBI_SIR_REQ_PAYLOAD = crate::Reg<ibi_sir_req_payload::IBI_SIR_REQ_PAYLOAD_SPEC>;
#[doc = "NA"]
pub mod ibi_sir_req_payload;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](ibi_sir_req_reject::R), [`W`](ibi_sir_req_reject::W)."]
pub type IBI_SIR_REQ_REJECT = crate::Reg<ibi_sir_req_reject::IBI_SIR_REQ_REJECT_SPEC>;
#[doc = "NA"]
pub mod ibi_sir_req_reject;
#[doc = "NA\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "NA"]
pub mod int_clr;
#[doc = "NA\n\nRead-write, reset value `0x08`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "NA"]
pub mod int_raw;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "NA"]
pub mod int_st;
#[doc = "The Interrupt status will be updated in INTR_STATUS register if corresponding Status Enable bit set.\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "The Interrupt status will be updated in INTR_STATUS register if corresponding Status Enable bit set."]
pub mod int_ena;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](reset_ctrl::R), [`W`](reset_ctrl::W)."]
pub type RESET_CTRL = crate::Reg<reset_ctrl::RESET_CTRL_SPEC>;
#[doc = "NA"]
pub mod reset_ctrl;
#[doc = "BUFFER_STATUS_LEVEL reflects the status level of Buffers in the controller.\n\nRead-only, reset value `0x10`. Fields: [`R`](buffer_status_level::R)."]
pub type BUFFER_STATUS_LEVEL = crate::Reg<buffer_status_level::BUFFER_STATUS_LEVEL_SPEC>;
#[doc = "BUFFER_STATUS_LEVEL reflects the status level of Buffers in the controller."]
pub mod buffer_status_level;
#[doc = "DATA_BUFFER_STATUS_LEVEL reflects the status level of the Buffers in the controller.\n\nRead-only, reset value `0x20`. Fields: [`R`](data_buffer_status_level::R)."]
pub type DATA_BUFFER_STATUS_LEVEL =
    crate::Reg<data_buffer_status_level::DATA_BUFFER_STATUS_LEVEL_SPEC>;
#[doc = "DATA_BUFFER_STATUS_LEVEL reflects the status level of the Buffers in the controller."]
pub mod data_buffer_status_level;
#[doc = "NA\n\nRead-only, reset value `0x03`. Fields: [`R`](present_state0::R)."]
pub type PRESENT_STATE0 = crate::Reg<present_state0::PRESENT_STATE0_SPEC>;
#[doc = "NA"]
pub mod present_state0;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](present_state1::R)."]
pub type PRESENT_STATE1 = crate::Reg<present_state1::PRESENT_STATE1_SPEC>;
#[doc = "NA"]
pub mod present_state1;
#[doc = "Pointer for Device Address Table\n\nRead-write, reset value `0`. Fields: [`R`](device_table::R), [`W`](device_table::W)."]
pub type DEVICE_TABLE = crate::Reg<device_table::DEVICE_TABLE_SPEC>;
#[doc = "Pointer for Device Address Table"]
pub mod device_table;
#[doc = "NA\n\nRead-write, reset value `0x0041_0410`. Fields: [`R`](time_out_value::R), [`W`](time_out_value::W)."]
pub type TIME_OUT_VALUE = crate::Reg<time_out_value::TIME_OUT_VALUE_SPEC>;
#[doc = "NA"]
pub mod time_out_value;
#[doc = "NA\n\nRead-write, reset value `0x0005_0019`. Fields: [`R`](scl_i3c_mst_od_time::R), [`W`](scl_i3c_mst_od_time::W)."]
pub type SCL_I3C_MST_OD_TIME = crate::Reg<scl_i3c_mst_od_time::SCL_I3C_MST_OD_TIME_SPEC>;
#[doc = "NA"]
pub mod scl_i3c_mst_od_time;
#[doc = "NA\n\nRead-write, reset value `0x0005_0005`. Fields: [`R`](scl_i3c_mst_pp_time::R), [`W`](scl_i3c_mst_pp_time::W)."]
pub type SCL_I3C_MST_PP_TIME = crate::Reg<scl_i3c_mst_pp_time::SCL_I3C_MST_PP_TIME_SPEC>;
#[doc = "NA"]
pub mod scl_i3c_mst_pp_time;
#[doc = "NA\n\nRead-write, reset value `0x004b_00a3`. Fields: [`R`](scl_i2c_fm_time::R), [`W`](scl_i2c_fm_time::W)."]
pub type SCL_I2C_FM_TIME = crate::Reg<scl_i2c_fm_time::SCL_I2C_FM_TIME_SPEC>;
#[doc = "NA"]
pub mod scl_i2c_fm_time;
#[doc = "NA\n\nRead-write, reset value `0x0021_003f`. Fields: [`R`](scl_i2c_fmp_time::R), [`W`](scl_i2c_fmp_time::W)."]
pub type SCL_I2C_FMP_TIME = crate::Reg<scl_i2c_fmp_time::SCL_I2C_FMP_TIME_SPEC>;
#[doc = "NA"]
pub mod scl_i2c_fmp_time;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](scl_ext_low_time::R), [`W`](scl_ext_low_time::W)."]
pub type SCL_EXT_LOW_TIME = crate::Reg<scl_ext_low_time::SCL_EXT_LOW_TIME_SPEC>;
#[doc = "NA"]
pub mod scl_ext_low_time;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](sda_sample_time::R), [`W`](sda_sample_time::W)."]
pub type SDA_SAMPLE_TIME = crate::Reg<sda_sample_time::SDA_SAMPLE_TIME_SPEC>;
#[doc = "NA"]
pub mod sda_sample_time;
#[doc = "NA\n\nRead-write, reset value `0x01`. Fields: [`R`](sda_hold_time::R), [`W`](sda_hold_time::W)."]
pub type SDA_HOLD_TIME = crate::Reg<sda_hold_time::SDA_HOLD_TIME_SPEC>;
#[doc = "NA"]
pub mod sda_hold_time;
#[doc = "NA\n\nRead-write, reset value `0x08`. Fields: [`R`](scl_start_hold::R), [`W`](scl_start_hold::W)."]
pub type SCL_START_HOLD = crate::Reg<scl_start_hold::SCL_START_HOLD_SPEC>;
#[doc = "NA"]
pub mod scl_start_hold;
#[doc = "NA\n\nRead-write, reset value `0x08`. Fields: [`R`](scl_rstart_setup::R), [`W`](scl_rstart_setup::W)."]
pub type SCL_RSTART_SETUP = crate::Reg<scl_rstart_setup::SCL_RSTART_SETUP_SPEC>;
#[doc = "NA"]
pub mod scl_rstart_setup;
#[doc = "NA\n\nRead-write, reset value `0x08`. Fields: [`R`](scl_stop_hold::R), [`W`](scl_stop_hold::W)."]
pub type SCL_STOP_HOLD = crate::Reg<scl_stop_hold::SCL_STOP_HOLD_SPEC>;
#[doc = "NA"]
pub mod scl_stop_hold;
#[doc = "NA\n\nRead-write, reset value `0x08`. Fields: [`R`](scl_stop_setup::R), [`W`](scl_stop_setup::W)."]
pub type SCL_STOP_SETUP = crate::Reg<scl_stop_setup::SCL_STOP_SETUP_SPEC>;
#[doc = "NA"]
pub mod scl_stop_setup;
#[doc = "NA\n\nRead-write, reset value `0x05`. Fields: [`R`](bus_free_time::R), [`W`](bus_free_time::W)."]
pub type BUS_FREE_TIME = crate::Reg<bus_free_time::BUS_FREE_TIME_SPEC>;
#[doc = "NA"]
pub mod bus_free_time;
#[doc = "NA\n\nRead-write, reset value `0x02`. Fields: [`R`](scl_termn_t_ext_low_time::R), [`W`](scl_termn_t_ext_low_time::W)."]
pub type SCL_TERMN_T_EXT_LOW_TIME =
    crate::Reg<scl_termn_t_ext_low_time::SCL_TERMN_T_EXT_LOW_TIME_SPEC>;
#[doc = "NA"]
pub mod scl_termn_t_ext_low_time;
#[doc = "NA\n\nRead-write, reset value `0x2023_0504`. Fields: [`R`](ver_id::R), [`W`](ver_id::W)."]
pub type VER_ID = crate::Reg<ver_id::VER_ID_SPEC>;
#[doc = "NA"]
pub mod ver_id;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](ver_type::R), [`W`](ver_type::W)."]
pub type VER_TYPE = crate::Reg<ver_type::VER_TYPE_SPEC>;
#[doc = "NA"]
pub mod ver_type;
#[doc = "NA\n\nRead-write, reset value `0x01`. Fields: [`R`](fpga_debug_probe::R), [`W`](fpga_debug_probe::W)."]
pub type FPGA_DEBUG_PROBE = crate::Reg<fpga_debug_probe::FPGA_DEBUG_PROBE_SPEC>;
#[doc = "NA"]
pub mod fpga_debug_probe;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](rnd_eco_cs::R), [`W`](rnd_eco_cs::W)."]
pub type RND_ECO_CS = crate::Reg<rnd_eco_cs::RND_ECO_CS_SPEC>;
#[doc = "NA"]
pub mod rnd_eco_cs;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](rnd_eco_low::R), [`W`](rnd_eco_low::W)."]
pub type RND_ECO_LOW = crate::Reg<rnd_eco_low::RND_ECO_LOW_SPEC>;
#[doc = "NA"]
pub mod rnd_eco_low;
#[doc = "NA\n\nRead-write, reset value `0xffff`. Fields: [`R`](rnd_eco_high::R), [`W`](rnd_eco_high::W)."]
pub type RND_ECO_HIGH = crate::Reg<rnd_eco_high::RND_ECO_HIGH_SPEC>;
#[doc = "NA"]
pub mod rnd_eco_high;
