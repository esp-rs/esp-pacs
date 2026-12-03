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
    #[doc = "0x00 - TWAI FD device id status register"]
    #[inline(always)]
    pub const fn device_id_version(self) -> DEVICE_ID_VERSION {
        unsafe { <DEVICE_ID_VERSION>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - TWAI FD mode setting register"]
    #[inline(always)]
    pub const fn mode_settings(self) -> MODE_SETTINGS {
        unsafe { <MODE_SETTINGS>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - TWAI FD status register"]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - TWAI FD command register"]
    #[inline(always)]
    pub const fn command(self) -> COMMAND {
        unsafe { <COMMAND>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - TWAI FD command register"]
    #[inline(always)]
    pub const fn int_stat(self) -> INT_STAT {
        unsafe { <INT_STAT>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - TWAI FD interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena_set(self) -> INT_ENA_SET {
        unsafe { <INT_ENA_SET>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - TWAI FD interrupt enable clear register"]
    #[inline(always)]
    pub const fn int_ena_clr(self) -> INT_ENA_CLR {
        unsafe { <INT_ENA_CLR>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - TWAI FD interrupt mask register"]
    #[inline(always)]
    pub const fn int_mask_set(self) -> INT_MASK_SET {
        unsafe { <INT_MASK_SET>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - TWAI FD interrupt mask clear register"]
    #[inline(always)]
    pub const fn int_mask_clr(self) -> INT_MASK_CLR {
        unsafe { <INT_MASK_CLR>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - TWAI FD bit-timing register"]
    #[inline(always)]
    pub const fn btr(self) -> BTR {
        unsafe { <BTR>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - TWAI FD bit-timing of FD register"]
    #[inline(always)]
    pub const fn btr_fd(self) -> BTR_FD {
        unsafe { <BTR_FD>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - TWAI FD error threshold and status register"]
    #[inline(always)]
    pub const fn ewl_erp_fault_state(self) -> EWL_ERP_FAULT_STATE {
        unsafe { <EWL_ERP_FAULT_STATE>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - TWAI FD error counters status register"]
    #[inline(always)]
    pub const fn rec_tec(self) -> REC_TEC {
        unsafe { <REC_TEC>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - TWAI FD special error counters status register"]
    #[inline(always)]
    pub const fn err_norm_err_fd(self) -> ERR_NORM_ERR_FD {
        unsafe { <ERR_NORM_ERR_FD>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - TWAI FD error counters pre-define configuration register"]
    #[inline(always)]
    pub const fn ctr_pres(self) -> CTR_PRES {
        unsafe { <CTR_PRES>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - TWAI FD filter A mask value register"]
    #[inline(always)]
    pub const fn filter_a_mask(self) -> FILTER_A_MASK {
        unsafe { <FILTER_A_MASK>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - TWAI FD filter A bit value register"]
    #[inline(always)]
    pub const fn filter_a_val(self) -> FILTER_A_VAL {
        unsafe { <FILTER_A_VAL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - TWAI FD filter B mask value register"]
    #[inline(always)]
    pub const fn filter_b_mask(self) -> FILTER_B_MASK {
        unsafe { <FILTER_B_MASK>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - TWAI FD filter B bit value register"]
    #[inline(always)]
    pub const fn filter_b_val(self) -> FILTER_B_VAL {
        unsafe { <FILTER_B_VAL>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - TWAI FD filter C mask value register"]
    #[inline(always)]
    pub const fn filter_c_mask(self) -> FILTER_C_MASK {
        unsafe { <FILTER_C_MASK>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - TWAI FD filter C bit value register"]
    #[inline(always)]
    pub const fn filter_c_val(self) -> FILTER_C_VAL {
        unsafe { <FILTER_C_VAL>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - TWAI FD filter range low value register"]
    #[inline(always)]
    pub const fn filter_ran_low(self) -> FILTER_RAN_LOW {
        unsafe { <FILTER_RAN_LOW>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - TWAI FD filter range high value register"]
    #[inline(always)]
    pub const fn filter_ran_high(self) -> FILTER_RAN_HIGH {
        unsafe { <FILTER_RAN_HIGH>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - TWAI FD filter control register"]
    #[inline(always)]
    pub const fn filter_control_filter_status(self) -> FILTER_CONTROL_FILTER_STATUS {
        unsafe { <FILTER_CONTROL_FILTER_STATUS>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - TWAI FD rx memory information register"]
    #[inline(always)]
    pub const fn rx_mem_info(self) -> RX_MEM_INFO {
        unsafe { <RX_MEM_INFO>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - TWAI FD rx memory pointer information register"]
    #[inline(always)]
    pub const fn rx_pointers(self) -> RX_POINTERS {
        unsafe { <RX_POINTERS>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - TWAI FD rx status & setting register"]
    #[inline(always)]
    pub const fn rx_status_rx_settings(self) -> RX_STATUS_RX_SETTINGS {
        unsafe { <RX_STATUS_RX_SETTINGS>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - TWAI FD received data register"]
    #[inline(always)]
    pub const fn rx_data(self) -> RX_DATA {
        unsafe { <RX_DATA>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - TWAI FD TX buffer status register"]
    #[inline(always)]
    pub const fn tx_status(self) -> TX_STATUS {
        unsafe { <TX_STATUS>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - TWAI FD TXT buffer command & information register"]
    #[inline(always)]
    pub const fn tx_command_txtb_info(self) -> TX_COMMAND_TXTB_INFO {
        unsafe { <TX_COMMAND_TXTB_INFO>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - TWAI FD TXT buffer command & information register"]
    #[inline(always)]
    pub const fn tx_priority(self) -> TX_PRIORITY {
        unsafe { <TX_PRIORITY>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - TWAI FD error capture & retransmit counter & arbitration lost & timestamp integration information register"]
    #[inline(always)]
    pub const fn err_capt_retr_ctr_alc_ts_info(self) -> ERR_CAPT_RETR_CTR_ALC_TS_INFO {
        unsafe { <ERR_CAPT_RETR_CTR_ALC_TS_INFO>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - TWAI FD transmit delay & secondary sample point configuration register"]
    #[inline(always)]
    pub const fn trv_delay_ssp_cfg(self) -> TRV_DELAY_SSP_CFG {
        unsafe { <TRV_DELAY_SSP_CFG>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - TWAI FD received frame counter register"]
    #[inline(always)]
    pub const fn rx_fr_ctr(self) -> RX_FR_CTR {
        unsafe { <RX_FR_CTR>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - TWAI FD transmitted frame counter register"]
    #[inline(always)]
    pub const fn tx_fr_ctr(self) -> TX_FR_CTR {
        unsafe { <TX_FR_CTR>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - TWAI FD debug register"]
    #[inline(always)]
    pub const fn debug(self) -> DEBUG {
        unsafe { <DEBUG>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - TWAI FD transmitted frame counter register"]
    #[inline(always)]
    pub const fn yolo(self) -> YOLO {
        unsafe { <YOLO>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - TWAI FD transmitted frame counter register"]
    #[inline(always)]
    pub const fn timestamp_low(self) -> TIMESTAMP_LOW {
        unsafe { <TIMESTAMP_LOW>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - TWAI FD transmitted frame counter register"]
    #[inline(always)]
    pub const fn timestamp_high(self) -> TIMESTAMP_HIGH {
        unsafe { <TIMESTAMP_HIGH>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x100..0x150 - TX buffer 1 frame memory word"]
    #[inline(always)]
    pub const fn txtb1_data(self, n: usize) -> TXTB1_DATA {
        #[allow(clippy::no_effect)]
        [(); 20][n];
        unsafe { <TXTB1_DATA>::from_ptr(self.ptr.wrapping_add(256 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x100..0x150 - TX buffer 1 frame memory word"]
    #[inline(always)]
    pub fn txtb1_data_iter(self) -> crate::ArrayIter<TXTB1_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(256), 4, 20) }
    }
    #[doc = "0x200..0x250 - TX buffer 2 frame memory word"]
    #[inline(always)]
    pub const fn txtb2_data(self, n: usize) -> TXTB2_DATA {
        #[allow(clippy::no_effect)]
        [(); 20][n];
        unsafe { <TXTB2_DATA>::from_ptr(self.ptr.wrapping_add(512 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x200..0x250 - TX buffer 2 frame memory word"]
    #[inline(always)]
    pub fn txtb2_data_iter(self) -> crate::ArrayIter<TXTB2_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(512), 4, 20) }
    }
    #[doc = "0x300..0x350 - TX buffer 3 frame memory word"]
    #[inline(always)]
    pub const fn txtb3_data(self, n: usize) -> TXTB3_DATA {
        #[allow(clippy::no_effect)]
        [(); 20][n];
        unsafe { <TXTB3_DATA>::from_ptr(self.ptr.wrapping_add(768 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x300..0x350 - TX buffer 3 frame memory word"]
    #[inline(always)]
    pub fn txtb3_data_iter(self) -> crate::ArrayIter<TXTB3_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(768), 4, 20) }
    }
    #[doc = "0x400..0x450 - TX buffer 4 frame memory word"]
    #[inline(always)]
    pub const fn txtb4_data(self, n: usize) -> TXTB4_DATA {
        #[allow(clippy::no_effect)]
        [(); 20][n];
        unsafe { <TXTB4_DATA>::from_ptr(self.ptr.wrapping_add(1024 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x400..0x450 - TX buffer 4 frame memory word"]
    #[inline(always)]
    pub fn txtb4_data_iter(self) -> crate::ArrayIter<TXTB4_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1024), 4, 20) }
    }
    #[doc = "0xfd4 - TWAIFD timer clock force enable register."]
    #[inline(always)]
    pub const fn timer_clk_en(self) -> TIMER_CLK_EN {
        unsafe { <TIMER_CLK_EN>::from_ptr(self.ptr.wrapping_add(4052).cast()) }
    }
    #[doc = "0xfd8 - TWAIFD raw interrupt register."]
    #[inline(always)]
    pub const fn timer_int_raw(self) -> TIMER_INT_RAW {
        unsafe { <TIMER_INT_RAW>::from_ptr(self.ptr.wrapping_add(4056).cast()) }
    }
    #[doc = "0xfdc - TWAIFD interrupt status register."]
    #[inline(always)]
    pub const fn timer_int_st(self) -> TIMER_INT_ST {
        unsafe { <TIMER_INT_ST>::from_ptr(self.ptr.wrapping_add(4060).cast()) }
    }
    #[doc = "0xfe0 - TWAIFD interrupt enable register."]
    #[inline(always)]
    pub const fn timer_int_ena(self) -> TIMER_INT_ENA {
        unsafe { <TIMER_INT_ENA>::from_ptr(self.ptr.wrapping_add(4064).cast()) }
    }
    #[doc = "0xfe4 - TWAIFD interrupt clear register."]
    #[inline(always)]
    pub const fn timer_int_clr(self) -> TIMER_INT_CLR {
        unsafe { <TIMER_INT_CLR>::from_ptr(self.ptr.wrapping_add(4068).cast()) }
    }
    #[doc = "0xfe8 - TWAI FD timer configure register."]
    #[inline(always)]
    pub const fn timer_cfg(self) -> TIMER_CFG {
        unsafe { <TIMER_CFG>::from_ptr(self.ptr.wrapping_add(4072).cast()) }
    }
    #[doc = "0xfec - TWAI FD timer pre-load value low register."]
    #[inline(always)]
    pub const fn timer_ld_val_l(self) -> TIMER_LD_VAL_L {
        unsafe { <TIMER_LD_VAL_L>::from_ptr(self.ptr.wrapping_add(4076).cast()) }
    }
    #[doc = "0xff0 - TWAI FD timer pre-load value high register."]
    #[inline(always)]
    pub const fn timer_ld_val_h(self) -> TIMER_LD_VAL_H {
        unsafe { <TIMER_LD_VAL_H>::from_ptr(self.ptr.wrapping_add(4080).cast()) }
    }
    #[doc = "0xff4 - TWAI FD timer count-to value low register."]
    #[inline(always)]
    pub const fn timer_ct_val_l(self) -> TIMER_CT_VAL_L {
        unsafe { <TIMER_CT_VAL_L>::from_ptr(self.ptr.wrapping_add(4084).cast()) }
    }
    #[doc = "0xff8 - TWAI FD timer count-to value high register."]
    #[inline(always)]
    pub const fn timer_ct_val_h(self) -> TIMER_CT_VAL_H {
        unsafe { <TIMER_CT_VAL_H>::from_ptr(self.ptr.wrapping_add(4088).cast()) }
    }
    #[doc = "0xffc - TWAI FD date version"]
    #[inline(always)]
    pub const fn date_ver(self) -> DATE_VER {
        unsafe { <DATE_VER>::from_ptr(self.ptr.wrapping_add(4092).cast()) }
    }
}
#[doc = "TWAI FD device id status register\n\nRead-only, reset value `0x0204_cafd`. Fields: [`R`](device_id_version::R)."]
pub type DEVICE_ID_VERSION = crate::Reg<device_id_version::DEVICE_ID_VERSION_SPEC>;
#[doc = "TWAI FD device id status register"]
pub mod device_id_version;
#[doc = "TWAI FD mode setting register\n\nRead-write, reset value `0x0200_0210`. Fields: [`R`](mode_settings::R), [`W`](mode_settings::W)."]
pub type MODE_SETTINGS = crate::Reg<mode_settings::MODE_SETTINGS_SPEC>;
#[doc = "TWAI FD mode setting register"]
pub mod mode_settings;
#[doc = "TWAI FD status register\n\nRead-only, reset value `0x0007_0084`. Fields: [`R`](status::R)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = "TWAI FD status register"]
pub mod status;
#[doc = "TWAI FD command register\n\nWrite-only, reset value `0`. Fields: [`W`](command::W)."]
pub type COMMAND = crate::Reg<command::COMMAND_SPEC>;
#[doc = "TWAI FD command register"]
pub mod command;
#[doc = "TWAI FD command register\n\nRead-write, reset value `0`. Fields: [`R`](int_stat::R), [`W`](int_stat::W)."]
pub type INT_STAT = crate::Reg<int_stat::INT_STAT_SPEC>;
#[doc = "TWAI FD command register"]
pub mod int_stat;
#[doc = "TWAI FD interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena_set::R), [`W`](int_ena_set::W)."]
pub type INT_ENA_SET = crate::Reg<int_ena_set::INT_ENA_SET_SPEC>;
#[doc = "TWAI FD interrupt enable register"]
pub mod int_ena_set;
#[doc = "TWAI FD interrupt enable clear register\n\nWrite-only, reset value `0`. Fields: [`W`](int_ena_clr::W)."]
pub type INT_ENA_CLR = crate::Reg<int_ena_clr::INT_ENA_CLR_SPEC>;
#[doc = "TWAI FD interrupt enable clear register"]
pub mod int_ena_clr;
#[doc = "TWAI FD interrupt mask register\n\nRead-write, reset value `0`. Fields: [`R`](int_mask_set::R), [`W`](int_mask_set::W)."]
pub type INT_MASK_SET = crate::Reg<int_mask_set::INT_MASK_SET_SPEC>;
#[doc = "TWAI FD interrupt mask register"]
pub mod int_mask_set;
#[doc = "TWAI FD interrupt mask clear register\n\nWrite-only, reset value `0`. Fields: [`W`](int_mask_clr::W)."]
pub type INT_MASK_CLR = crate::Reg<int_mask_clr::INT_MASK_CLR_SPEC>;
#[doc = "TWAI FD interrupt mask clear register"]
pub mod int_mask_clr;
#[doc = "TWAI FD bit-timing register\n\nRead-write, reset value `0x1050_a185`. Fields: [`R`](btr::R), [`W`](btr::W)."]
pub type BTR = crate::Reg<btr::BTR_SPEC>;
#[doc = "TWAI FD bit-timing register"]
pub mod btr;
#[doc = "TWAI FD bit-timing of FD register\n\nRead-write, reset value `0x1020_6183`. Fields: [`R`](btr_fd::R), [`W`](btr_fd::W)."]
pub type BTR_FD = crate::Reg<btr_fd::BTR_FD_SPEC>;
#[doc = "TWAI FD bit-timing of FD register"]
pub mod btr_fd;
#[doc = "TWAI FD error threshold and status register\n\nRead-write, reset value `0x0004_8060`. Fields: [`R`](ewl_erp_fault_state::R), [`W`](ewl_erp_fault_state::W)."]
pub type EWL_ERP_FAULT_STATE = crate::Reg<ewl_erp_fault_state::EWL_ERP_FAULT_STATE_SPEC>;
#[doc = "TWAI FD error threshold and status register"]
pub mod ewl_erp_fault_state;
#[doc = "TWAI FD error counters status register\n\nRead-only, reset value `0`. Fields: [`R`](rec_tec::R)."]
pub type REC_TEC = crate::Reg<rec_tec::REC_TEC_SPEC>;
#[doc = "TWAI FD error counters status register"]
pub mod rec_tec;
#[doc = "TWAI FD special error counters status register\n\nRead-only, reset value `0`. Fields: [`R`](err_norm_err_fd::R)."]
pub type ERR_NORM_ERR_FD = crate::Reg<err_norm_err_fd::ERR_NORM_ERR_FD_SPEC>;
#[doc = "TWAI FD special error counters status register"]
pub mod err_norm_err_fd;
#[doc = "TWAI FD error counters pre-define configuration register\n\nWrite-only, reset value `0`. Fields: [`W`](ctr_pres::W)."]
pub type CTR_PRES = crate::Reg<ctr_pres::CTR_PRES_SPEC>;
#[doc = "TWAI FD error counters pre-define configuration register"]
pub mod ctr_pres;
#[doc = "TWAI FD filter A mask value register\n\nRead-write, reset value `0`. Fields: [`R`](filter_a_mask::R), [`W`](filter_a_mask::W)."]
pub type FILTER_A_MASK = crate::Reg<filter_a_mask::FILTER_A_MASK_SPEC>;
#[doc = "TWAI FD filter A mask value register"]
pub mod filter_a_mask;
#[doc = "TWAI FD filter A bit value register\n\nRead-write, reset value `0`. Fields: [`R`](filter_a_val::R), [`W`](filter_a_val::W)."]
pub type FILTER_A_VAL = crate::Reg<filter_a_val::FILTER_A_VAL_SPEC>;
#[doc = "TWAI FD filter A bit value register"]
pub mod filter_a_val;
#[doc = "TWAI FD filter B mask value register\n\nRead-write, reset value `0`. Fields: [`R`](filter_b_mask::R), [`W`](filter_b_mask::W)."]
pub type FILTER_B_MASK = crate::Reg<filter_b_mask::FILTER_B_MASK_SPEC>;
#[doc = "TWAI FD filter B mask value register"]
pub mod filter_b_mask;
#[doc = "TWAI FD filter B bit value register\n\nRead-write, reset value `0`. Fields: [`R`](filter_b_val::R), [`W`](filter_b_val::W)."]
pub type FILTER_B_VAL = crate::Reg<filter_b_val::FILTER_B_VAL_SPEC>;
#[doc = "TWAI FD filter B bit value register"]
pub mod filter_b_val;
#[doc = "TWAI FD filter C mask value register\n\nRead-write, reset value `0`. Fields: [`R`](filter_c_mask::R), [`W`](filter_c_mask::W)."]
pub type FILTER_C_MASK = crate::Reg<filter_c_mask::FILTER_C_MASK_SPEC>;
#[doc = "TWAI FD filter C mask value register"]
pub mod filter_c_mask;
#[doc = "TWAI FD filter C bit value register\n\nRead-write, reset value `0`. Fields: [`R`](filter_c_val::R), [`W`](filter_c_val::W)."]
pub type FILTER_C_VAL = crate::Reg<filter_c_val::FILTER_C_VAL_SPEC>;
#[doc = "TWAI FD filter C bit value register"]
pub mod filter_c_val;
#[doc = "TWAI FD filter range low value register\n\nRead-write, reset value `0`. Fields: [`R`](filter_ran_low::R), [`W`](filter_ran_low::W)."]
pub type FILTER_RAN_LOW = crate::Reg<filter_ran_low::FILTER_RAN_LOW_SPEC>;
#[doc = "TWAI FD filter range low value register"]
pub mod filter_ran_low;
#[doc = "TWAI FD filter range high value register\n\nRead-write, reset value `0`. Fields: [`R`](filter_ran_high::R), [`W`](filter_ran_high::W)."]
pub type FILTER_RAN_HIGH = crate::Reg<filter_ran_high::FILTER_RAN_HIGH_SPEC>;
#[doc = "TWAI FD filter range high value register"]
pub mod filter_ran_high;
#[doc = "TWAI FD filter control register\n\nRead-write, reset value `0x000f_000f`. Fields: [`R`](filter_control_filter_status::R), [`W`](filter_control_filter_status::W)."]
pub type FILTER_CONTROL_FILTER_STATUS =
    crate::Reg<filter_control_filter_status::FILTER_CONTROL_FILTER_STATUS_SPEC>;
#[doc = "TWAI FD filter control register"]
pub mod filter_control_filter_status;
#[doc = "TWAI FD rx memory information register\n\nRead-only, reset value `0x0080_0080`. Fields: [`R`](rx_mem_info::R)."]
pub type RX_MEM_INFO = crate::Reg<rx_mem_info::RX_MEM_INFO_SPEC>;
#[doc = "TWAI FD rx memory information register"]
pub mod rx_mem_info;
#[doc = "TWAI FD rx memory pointer information register\n\nRead-only, reset value `0`. Fields: [`R`](rx_pointers::R)."]
pub type RX_POINTERS = crate::Reg<rx_pointers::RX_POINTERS_SPEC>;
#[doc = "TWAI FD rx memory pointer information register"]
pub mod rx_pointers;
#[doc = "TWAI FD rx status & setting register\n\nRead-write, reset value `0x01`. Fields: [`R`](rx_status_rx_settings::R), [`W`](rx_status_rx_settings::W)."]
pub type RX_STATUS_RX_SETTINGS = crate::Reg<rx_status_rx_settings::RX_STATUS_RX_SETTINGS_SPEC>;
#[doc = "TWAI FD rx status & setting register"]
pub mod rx_status_rx_settings;
#[doc = "TWAI FD received data register\n\nRead-only, reset value `0`. Fields: [`R`](rx_data::R)."]
pub type RX_DATA = crate::Reg<rx_data::RX_DATA_SPEC>;
#[doc = "TWAI FD received data register"]
pub mod rx_data;
#[doc = "TWAI FD TX buffer status register\n\nRead-only, reset value `0x8888`. Fields: [`R`](tx_status::R)."]
pub type TX_STATUS = crate::Reg<tx_status::TX_STATUS_SPEC>;
#[doc = "TWAI FD TX buffer status register"]
pub mod tx_status;
#[doc = "TWAI FD TXT buffer command & information register\n\nRead-write, reset value `0x0004_0000`. Fields: [`R`](tx_command_txtb_info::R), [`W`](tx_command_txtb_info::W)."]
pub type TX_COMMAND_TXTB_INFO = crate::Reg<tx_command_txtb_info::TX_COMMAND_TXTB_INFO_SPEC>;
#[doc = "TWAI FD TXT buffer command & information register"]
pub mod tx_command_txtb_info;
#[doc = "TWAI FD TXT buffer command & information register\n\nRead-write, reset value `0x01`. Fields: [`R`](tx_priority::R), [`W`](tx_priority::W)."]
pub type TX_PRIORITY = crate::Reg<tx_priority::TX_PRIORITY_SPEC>;
#[doc = "TWAI FD TXT buffer command & information register"]
pub mod tx_priority;
#[doc = "TWAI FD error capture & retransmit counter & arbitration lost & timestamp integration information register\n\nRead-only, reset value `0x1f`. Fields: [`R`](err_capt_retr_ctr_alc_ts_info::R)."]
pub type ERR_CAPT_RETR_CTR_ALC_TS_INFO =
    crate::Reg<err_capt_retr_ctr_alc_ts_info::ERR_CAPT_RETR_CTR_ALC_TS_INFO_SPEC>;
#[doc = "TWAI FD error capture & retransmit counter & arbitration lost & timestamp integration information register"]
pub mod err_capt_retr_ctr_alc_ts_info;
#[doc = "TWAI FD transmit delay & secondary sample point configuration register\n\nRead-write, reset value `0x000a_0000`. Fields: [`R`](trv_delay_ssp_cfg::R), [`W`](trv_delay_ssp_cfg::W)."]
pub type TRV_DELAY_SSP_CFG = crate::Reg<trv_delay_ssp_cfg::TRV_DELAY_SSP_CFG_SPEC>;
#[doc = "TWAI FD transmit delay & secondary sample point configuration register"]
pub mod trv_delay_ssp_cfg;
#[doc = "TWAI FD received frame counter register\n\nRead-only, reset value `0`. Fields: [`R`](rx_fr_ctr::R)."]
pub type RX_FR_CTR = crate::Reg<rx_fr_ctr::RX_FR_CTR_SPEC>;
#[doc = "TWAI FD received frame counter register"]
pub mod rx_fr_ctr;
#[doc = "TWAI FD transmitted frame counter register\n\nRead-only, reset value `0`. Fields: [`R`](tx_fr_ctr::R)."]
pub type TX_FR_CTR = crate::Reg<tx_fr_ctr::TX_FR_CTR_SPEC>;
#[doc = "TWAI FD transmitted frame counter register"]
pub mod tx_fr_ctr;
#[doc = "TWAI FD debug register\n\nRead-only, reset value `0`. Fields: [`R`](debug::R)."]
pub type DEBUG = crate::Reg<debug::DEBUG_SPEC>;
#[doc = "TWAI FD debug register"]
pub mod debug;
#[doc = "TWAI FD transmitted frame counter register\n\nRead-only, reset value `0xdead_beef`. Fields: [`R`](yolo::R)."]
pub type YOLO = crate::Reg<yolo::YOLO_SPEC>;
#[doc = "TWAI FD transmitted frame counter register"]
pub mod yolo;
#[doc = "TWAI FD transmitted frame counter register\n\nRead-only, reset value `0`. Fields: [`R`](timestamp_low::R)."]
pub type TIMESTAMP_LOW = crate::Reg<timestamp_low::TIMESTAMP_LOW_SPEC>;
#[doc = "TWAI FD transmitted frame counter register"]
pub mod timestamp_low;
#[doc = "TWAI FD transmitted frame counter register\n\nRead-only, reset value `0`. Fields: [`R`](timestamp_high::R)."]
pub type TIMESTAMP_HIGH = crate::Reg<timestamp_high::TIMESTAMP_HIGH_SPEC>;
#[doc = "TWAI FD transmitted frame counter register"]
pub mod timestamp_high;
#[doc = "TX buffer 1 frame memory word\n\nWrite-only, reset value `0`. Fields: [`W`](txtb1_data::W)."]
pub type TXTB1_DATA = crate::Reg<txtb1_data::TXTB1_DATA_SPEC>;
#[doc = "TX buffer 1 frame memory word"]
pub mod txtb1_data;
#[doc = "TX buffer 2 frame memory word\n\nWrite-only, reset value `0`. Fields: [`W`](txtb2_data::W)."]
pub type TXTB2_DATA = crate::Reg<txtb2_data::TXTB2_DATA_SPEC>;
#[doc = "TX buffer 2 frame memory word"]
pub mod txtb2_data;
#[doc = "TX buffer 3 frame memory word\n\nWrite-only, reset value `0`. Fields: [`W`](txtb3_data::W)."]
pub type TXTB3_DATA = crate::Reg<txtb3_data::TXTB3_DATA_SPEC>;
#[doc = "TX buffer 3 frame memory word"]
pub mod txtb3_data;
#[doc = "TX buffer 4 frame memory word\n\nWrite-only, reset value `0`. Fields: [`W`](txtb4_data::W)."]
pub type TXTB4_DATA = crate::Reg<txtb4_data::TXTB4_DATA_SPEC>;
#[doc = "TX buffer 4 frame memory word"]
pub mod txtb4_data;
#[doc = "TWAIFD timer clock force enable register.\n\nRead-write, reset value `0`. Fields: [`R`](timer_clk_en::R), [`W`](timer_clk_en::W)."]
pub type TIMER_CLK_EN = crate::Reg<timer_clk_en::TIMER_CLK_EN_SPEC>;
#[doc = "TWAIFD timer clock force enable register."]
pub mod timer_clk_en;
#[doc = "TWAIFD raw interrupt register.\n\nRead-only, reset value `0`. Fields: [`R`](timer_int_raw::R)."]
pub type TIMER_INT_RAW = crate::Reg<timer_int_raw::TIMER_INT_RAW_SPEC>;
#[doc = "TWAIFD raw interrupt register."]
pub mod timer_int_raw;
#[doc = "TWAIFD interrupt status register.\n\nRead-only, reset value `0`. Fields: [`R`](timer_int_st::R)."]
pub type TIMER_INT_ST = crate::Reg<timer_int_st::TIMER_INT_ST_SPEC>;
#[doc = "TWAIFD interrupt status register."]
pub mod timer_int_st;
#[doc = "TWAIFD interrupt enable register.\n\nRead-write, reset value `0`. Fields: [`R`](timer_int_ena::R), [`W`](timer_int_ena::W)."]
pub type TIMER_INT_ENA = crate::Reg<timer_int_ena::TIMER_INT_ENA_SPEC>;
#[doc = "TWAIFD interrupt enable register."]
pub mod timer_int_ena;
#[doc = "TWAIFD interrupt clear register.\n\nWrite-only, reset value `0`. Fields: [`W`](timer_int_clr::W)."]
pub type TIMER_INT_CLR = crate::Reg<timer_int_clr::TIMER_INT_CLR_SPEC>;
#[doc = "TWAIFD interrupt clear register."]
pub mod timer_int_clr;
#[doc = "TWAI FD timer configure register.\n\nRead-write, reset value `0x0100`. Fields: [`R`](timer_cfg::R), [`W`](timer_cfg::W)."]
pub type TIMER_CFG = crate::Reg<timer_cfg::TIMER_CFG_SPEC>;
#[doc = "TWAI FD timer configure register."]
pub mod timer_cfg;
#[doc = "TWAI FD timer pre-load value low register.\n\nRead-write, reset value `0`. Fields: [`R`](timer_ld_val_l::R), [`W`](timer_ld_val_l::W)."]
pub type TIMER_LD_VAL_L = crate::Reg<timer_ld_val_l::TIMER_LD_VAL_L_SPEC>;
#[doc = "TWAI FD timer pre-load value low register."]
pub mod timer_ld_val_l;
#[doc = "TWAI FD timer pre-load value high register.\n\nRead-write, reset value `0`. Fields: [`R`](timer_ld_val_h::R), [`W`](timer_ld_val_h::W)."]
pub type TIMER_LD_VAL_H = crate::Reg<timer_ld_val_h::TIMER_LD_VAL_H_SPEC>;
#[doc = "TWAI FD timer pre-load value high register."]
pub mod timer_ld_val_h;
#[doc = "TWAI FD timer count-to value low register.\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](timer_ct_val_l::R), [`W`](timer_ct_val_l::W)."]
pub type TIMER_CT_VAL_L = crate::Reg<timer_ct_val_l::TIMER_CT_VAL_L_SPEC>;
#[doc = "TWAI FD timer count-to value low register."]
pub mod timer_ct_val_l;
#[doc = "TWAI FD timer count-to value high register.\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](timer_ct_val_h::R), [`W`](timer_ct_val_h::W)."]
pub type TIMER_CT_VAL_H = crate::Reg<timer_ct_val_h::TIMER_CT_VAL_H_SPEC>;
#[doc = "TWAI FD timer count-to value high register."]
pub mod timer_ct_val_h;
#[doc = "TWAI FD date version\n\nRead-write, reset value `0x0231_2150`. Fields: [`R`](date_ver::R), [`W`](date_ver::W)."]
pub type DATE_VER = crate::Reg<date_ver::DATE_VER_SPEC>;
#[doc = "TWAI FD date version"]
pub mod date_ver;
