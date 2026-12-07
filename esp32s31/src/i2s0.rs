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
    #[doc = "0x0c - I2S interrupt raw register, valid in level."]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - I2S interrupt status register."]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - I2S interrupt enable register."]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - I2S interrupt clear register."]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x20 - I2S RX configure register"]
    #[inline(always)]
    pub const fn rx_conf(self) -> RX_CONF {
        unsafe { <RX_CONF>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - I2S TX configure register"]
    #[inline(always)]
    pub const fn tx_conf(self) -> TX_CONF {
        unsafe { <TX_CONF>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - I2S RX configure register 1"]
    #[inline(always)]
    pub const fn rx_conf1(self) -> RX_CONF1 {
        unsafe { <RX_CONF1>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - I2S TX configure register 1"]
    #[inline(always)]
    pub const fn tx_conf1(self) -> TX_CONF1 {
        unsafe { <TX_CONF1>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - I2S RX configure register 1"]
    #[inline(always)]
    pub const fn rx_recomb_ctrl(self) -> RX_RECOMB_CTRL {
        unsafe { <RX_RECOMB_CTRL>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - I2S RX recombined-dma-channel configuration register"]
    #[inline(always)]
    pub const fn rx_recomb_dma_ch0(self) -> RX_RECOMB_DMA_CH0 {
        unsafe { <RX_RECOMB_DMA_CH0>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - I2S RX recombined-dma-channel configuration register"]
    #[inline(always)]
    pub const fn rx_recomb_dma_ch1(self) -> RX_RECOMB_DMA_CH1 {
        unsafe { <RX_RECOMB_DMA_CH1>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - I2S RX recombined-dma-channel configuration register"]
    #[inline(always)]
    pub const fn rx_recomb_dma_ch2(self) -> RX_RECOMB_DMA_CH2 {
        unsafe { <RX_RECOMB_DMA_CH2>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - I2S RX recombined-dma-channel configuration register"]
    #[inline(always)]
    pub const fn rx_recomb_dma_ch3(self) -> RX_RECOMB_DMA_CH3 {
        unsafe { <RX_RECOMB_DMA_CH3>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - I2S TX PCM2PDM configuration register"]
    #[inline(always)]
    pub const fn tx_pcm2pdm_conf(self) -> TX_PCM2PDM_CONF {
        unsafe { <TX_PCM2PDM_CONF>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - I2S TX PCM2PDM configuration register"]
    #[inline(always)]
    pub const fn tx_pcm2pdm_conf1(self) -> TX_PCM2PDM_CONF1 {
        unsafe { <TX_PCM2PDM_CONF1>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - I2S RX configure register"]
    #[inline(always)]
    pub const fn rx_pdm2pcm_conf(self) -> RX_PDM2PCM_CONF {
        unsafe { <RX_PDM2PCM_CONF>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - I2S TX TDM mode control register"]
    #[inline(always)]
    pub const fn rx_tdm_ctrl(self) -> RX_TDM_CTRL {
        unsafe { <RX_TDM_CTRL>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - I2S TX TDM mode control register"]
    #[inline(always)]
    pub const fn tx_tdm_ctrl(self) -> TX_TDM_CTRL {
        unsafe { <TX_TDM_CTRL>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - I2S RX timing control register"]
    #[inline(always)]
    pub const fn rx_timing(self) -> RX_TIMING {
        unsafe { <RX_TIMING>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - I2S TX timing control register"]
    #[inline(always)]
    pub const fn tx_timing(self) -> TX_TIMING {
        unsafe { <TX_TIMING>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - I2S HUNG configure register."]
    #[inline(always)]
    pub const fn lc_hung_conf(self) -> LC_HUNG_CONF {
        unsafe { <LC_HUNG_CONF>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - I2S RX data number control register."]
    #[inline(always)]
    pub const fn rxeof_num(self) -> RXEOF_NUM {
        unsafe { <RXEOF_NUM>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - I2S signal data register"]
    #[inline(always)]
    pub const fn conf_sigle_data(self) -> CONF_SIGLE_DATA {
        unsafe { <CONF_SIGLE_DATA>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - I2S TX status register"]
    #[inline(always)]
    pub const fn state(self) -> STATE {
        unsafe { <STATE>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - I2S ETM configure register"]
    #[inline(always)]
    pub const fn etm_conf(self) -> ETM_CONF {
        unsafe { <ETM_CONF>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - I2S sync counter register"]
    #[inline(always)]
    pub const fn ideal_cnt(self) -> IDEAL_CNT {
        unsafe { <IDEAL_CNT>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - I2S sync counter register"]
    #[inline(always)]
    pub const fn fifo_cnt(self) -> FIFO_CNT {
        unsafe { <FIFO_CNT>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - I2S sync counter register"]
    #[inline(always)]
    pub const fn bck_cnt(self) -> BCK_CNT {
        unsafe { <BCK_CNT>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - I2S sync counter register"]
    #[inline(always)]
    pub const fn cnt_diff(self) -> CNT_DIFF {
        unsafe { <CNT_DIFF>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - I2S sync counter register"]
    #[inline(always)]
    pub const fn sync_sw_thres(self) -> SYNC_SW_THRES {
        unsafe { <SYNC_SW_THRES>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - I2S sync counter register"]
    #[inline(always)]
    pub const fn sync_hw_thres(self) -> SYNC_HW_THRES {
        unsafe { <SYNC_HW_THRES>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - I2S TX hardware sync function configuration register"]
    #[inline(always)]
    pub const fn hw_sync_conf(self) -> HW_SYNC_CONF {
        unsafe { <HW_SYNC_CONF>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - I2S TX hardware sync function configuration register"]
    #[inline(always)]
    pub const fn hw_sync_data(self) -> HW_SYNC_DATA {
        unsafe { <HW_SYNC_DATA>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0xf4 - I2S TX status register"]
    #[inline(always)]
    pub const fn destination(self) -> DESTINATION {
        unsafe { <DESTINATION>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - Clock gate register"]
    #[inline(always)]
    pub const fn clk_gate(self) -> CLK_GATE {
        unsafe { <CLK_GATE>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "I2S interrupt raw register, valid in level.\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "I2S interrupt raw register, valid in level."]
pub mod int_raw;
#[doc = "I2S interrupt status register.\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "I2S interrupt status register."]
pub mod int_st;
#[doc = "I2S interrupt enable register.\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "I2S interrupt enable register."]
pub mod int_ena;
#[doc = "I2S interrupt clear register.\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "I2S interrupt clear register."]
pub mod int_clr;
#[doc = "I2S RX configure register\n\nRead-write, reset value `0x00c0_b600`. Fields: [`R`](rx_conf::R), [`W`](rx_conf::W)."]
pub type RX_CONF = crate::Reg<rx_conf::RX_CONF_SPEC>;
#[doc = "I2S RX configure register"]
pub mod rx_conf;
#[doc = "I2S TX configure register\n\nRead-write, reset value `0x00c0_f210`. Fields: [`R`](tx_conf::R), [`W`](tx_conf::W)."]
pub type TX_CONF = crate::Reg<tx_conf::TX_CONF_SPEC>;
#[doc = "I2S TX configure register"]
pub mod tx_conf;
#[doc = "I2S RX configure register 1\n\nRead-write, reset value `0x787b_c000`. Fields: [`R`](rx_conf1::R), [`W`](rx_conf1::W)."]
pub type RX_CONF1 = crate::Reg<rx_conf1::RX_CONF1_SPEC>;
#[doc = "I2S RX configure register 1"]
pub mod rx_conf1;
#[doc = "I2S TX configure register 1\n\nRead-write, reset value `0x787b_c000`. Fields: [`R`](tx_conf1::R), [`W`](tx_conf1::W)."]
pub type TX_CONF1 = crate::Reg<tx_conf1::TX_CONF1_SPEC>;
#[doc = "I2S TX configure register 1"]
pub mod tx_conf1;
#[doc = "I2S RX configure register 1\n\nRead-write, reset value `0`. Fields: [`R`](rx_recomb_ctrl::R), [`W`](rx_recomb_ctrl::W)."]
pub type RX_RECOMB_CTRL = crate::Reg<rx_recomb_ctrl::RX_RECOMB_CTRL_SPEC>;
#[doc = "I2S RX configure register 1"]
pub mod rx_recomb_ctrl;
#[doc = "I2S RX recombined-dma-channel configuration register\n\nRead-write, reset value `0`. Fields: [`R`](rx_recomb_dma_ch0::R), [`W`](rx_recomb_dma_ch0::W)."]
pub type RX_RECOMB_DMA_CH0 = crate::Reg<rx_recomb_dma_ch0::RX_RECOMB_DMA_CH0_SPEC>;
#[doc = "I2S RX recombined-dma-channel configuration register"]
pub mod rx_recomb_dma_ch0;
#[doc = "I2S RX recombined-dma-channel configuration register\n\nRead-write, reset value `0`. Fields: [`R`](rx_recomb_dma_ch1::R), [`W`](rx_recomb_dma_ch1::W)."]
pub type RX_RECOMB_DMA_CH1 = crate::Reg<rx_recomb_dma_ch1::RX_RECOMB_DMA_CH1_SPEC>;
#[doc = "I2S RX recombined-dma-channel configuration register"]
pub mod rx_recomb_dma_ch1;
#[doc = "I2S RX recombined-dma-channel configuration register\n\nRead-write, reset value `0`. Fields: [`R`](rx_recomb_dma_ch2::R), [`W`](rx_recomb_dma_ch2::W)."]
pub type RX_RECOMB_DMA_CH2 = crate::Reg<rx_recomb_dma_ch2::RX_RECOMB_DMA_CH2_SPEC>;
#[doc = "I2S RX recombined-dma-channel configuration register"]
pub mod rx_recomb_dma_ch2;
#[doc = "I2S RX recombined-dma-channel configuration register\n\nRead-write, reset value `0`. Fields: [`R`](rx_recomb_dma_ch3::R), [`W`](rx_recomb_dma_ch3::W)."]
pub type RX_RECOMB_DMA_CH3 = crate::Reg<rx_recomb_dma_ch3::RX_RECOMB_DMA_CH3_SPEC>;
#[doc = "I2S RX recombined-dma-channel configuration register"]
pub mod rx_recomb_dma_ch3;
#[doc = "I2S TX PCM2PDM configuration register\n\nRead-write, reset value `0x004a_a004`. Fields: [`R`](tx_pcm2pdm_conf::R), [`W`](tx_pcm2pdm_conf::W)."]
pub type TX_PCM2PDM_CONF = crate::Reg<tx_pcm2pdm_conf::TX_PCM2PDM_CONF_SPEC>;
#[doc = "I2S TX PCM2PDM configuration register"]
pub mod tx_pcm2pdm_conf;
#[doc = "I2S TX PCM2PDM configuration register\n\nRead-write, reset value `0x03f7_83c0`. Fields: [`R`](tx_pcm2pdm_conf1::R), [`W`](tx_pcm2pdm_conf1::W)."]
pub type TX_PCM2PDM_CONF1 = crate::Reg<tx_pcm2pdm_conf1::TX_PCM2PDM_CONF1_SPEC>;
#[doc = "I2S TX PCM2PDM configuration register"]
pub mod tx_pcm2pdm_conf1;
#[doc = "I2S RX configure register\n\nRead-write, reset value `0xf820_0000`. Fields: [`R`](rx_pdm2pcm_conf::R), [`W`](rx_pdm2pcm_conf::W)."]
pub type RX_PDM2PCM_CONF = crate::Reg<rx_pdm2pcm_conf::RX_PDM2PCM_CONF_SPEC>;
#[doc = "I2S RX configure register"]
pub mod rx_pdm2pcm_conf;
#[doc = "I2S TX TDM mode control register\n\nRead-write, reset value `0xffff`. Fields: [`R`](rx_tdm_ctrl::R), [`W`](rx_tdm_ctrl::W)."]
pub type RX_TDM_CTRL = crate::Reg<rx_tdm_ctrl::RX_TDM_CTRL_SPEC>;
#[doc = "I2S TX TDM mode control register"]
pub mod rx_tdm_ctrl;
#[doc = "I2S TX TDM mode control register\n\nRead-write, reset value `0xffff`. Fields: [`R`](tx_tdm_ctrl::R), [`W`](tx_tdm_ctrl::W)."]
pub type TX_TDM_CTRL = crate::Reg<tx_tdm_ctrl::TX_TDM_CTRL_SPEC>;
#[doc = "I2S TX TDM mode control register"]
pub mod tx_tdm_ctrl;
#[doc = "I2S RX timing control register\n\nRead-write, reset value `0`. Fields: [`R`](rx_timing::R), [`W`](rx_timing::W)."]
pub type RX_TIMING = crate::Reg<rx_timing::RX_TIMING_SPEC>;
#[doc = "I2S RX timing control register"]
pub mod rx_timing;
#[doc = "I2S TX timing control register\n\nRead-write, reset value `0`. Fields: [`R`](tx_timing::R), [`W`](tx_timing::W)."]
pub type TX_TIMING = crate::Reg<tx_timing::TX_TIMING_SPEC>;
#[doc = "I2S TX timing control register"]
pub mod tx_timing;
#[doc = "I2S HUNG configure register.\n\nRead-write, reset value `0x0810`. Fields: [`R`](lc_hung_conf::R), [`W`](lc_hung_conf::W)."]
pub type LC_HUNG_CONF = crate::Reg<lc_hung_conf::LC_HUNG_CONF_SPEC>;
#[doc = "I2S HUNG configure register."]
pub mod lc_hung_conf;
#[doc = "I2S RX data number control register.\n\nRead-write, reset value `0x40`. Fields: [`R`](rxeof_num::R), [`W`](rxeof_num::W)."]
pub type RXEOF_NUM = crate::Reg<rxeof_num::RXEOF_NUM_SPEC>;
#[doc = "I2S RX data number control register."]
pub mod rxeof_num;
#[doc = "I2S signal data register\n\nRead-write, reset value `0`. Fields: [`R`](conf_sigle_data::R), [`W`](conf_sigle_data::W)."]
pub type CONF_SIGLE_DATA = crate::Reg<conf_sigle_data::CONF_SIGLE_DATA_SPEC>;
#[doc = "I2S signal data register"]
pub mod conf_sigle_data;
#[doc = "I2S TX status register\n\nRead-only, reset value `0x01`. Fields: [`R`](state::R)."]
pub type STATE = crate::Reg<state::STATE_SPEC>;
#[doc = "I2S TX status register"]
pub mod state;
#[doc = "I2S ETM configure register\n\nRead-write, reset value `0x0010_0040`. Fields: [`R`](etm_conf::R), [`W`](etm_conf::W)."]
pub type ETM_CONF = crate::Reg<etm_conf::ETM_CONF_SPEC>;
#[doc = "I2S ETM configure register"]
pub mod etm_conf;
#[doc = "I2S sync counter register\n\nRead-write, reset value `0`. Fields: [`R`](ideal_cnt::R), [`W`](ideal_cnt::W)."]
pub type IDEAL_CNT = crate::Reg<ideal_cnt::IDEAL_CNT_SPEC>;
#[doc = "I2S sync counter register"]
pub mod ideal_cnt;
#[doc = "I2S sync counter register\n\nRead-write, reset value `0`. Fields: [`R`](fifo_cnt::R), [`W`](fifo_cnt::W)."]
pub type FIFO_CNT = crate::Reg<fifo_cnt::FIFO_CNT_SPEC>;
#[doc = "I2S sync counter register"]
pub mod fifo_cnt;
#[doc = "I2S sync counter register\n\nRead-write, reset value `0`. Fields: [`R`](bck_cnt::R), [`W`](bck_cnt::W)."]
pub type BCK_CNT = crate::Reg<bck_cnt::BCK_CNT_SPEC>;
#[doc = "I2S sync counter register"]
pub mod bck_cnt;
#[doc = "I2S sync counter register\n\nRead-write, reset value `0`. Fields: [`R`](cnt_diff::R), [`W`](cnt_diff::W)."]
pub type CNT_DIFF = crate::Reg<cnt_diff::CNT_DIFF_SPEC>;
#[doc = "I2S sync counter register"]
pub mod cnt_diff;
#[doc = "I2S sync counter register\n\nRead-write, reset value `0`. Fields: [`R`](sync_sw_thres::R), [`W`](sync_sw_thres::W)."]
pub type SYNC_SW_THRES = crate::Reg<sync_sw_thres::SYNC_SW_THRES_SPEC>;
#[doc = "I2S sync counter register"]
pub mod sync_sw_thres;
#[doc = "I2S sync counter register\n\nRead-write, reset value `0`. Fields: [`R`](sync_hw_thres::R), [`W`](sync_hw_thres::W)."]
pub type SYNC_HW_THRES = crate::Reg<sync_hw_thres::SYNC_HW_THRES_SPEC>;
#[doc = "I2S sync counter register"]
pub mod sync_hw_thres;
#[doc = "I2S TX hardware sync function configuration register\n\nRead-write, reset value `0`. Fields: [`R`](hw_sync_conf::R), [`W`](hw_sync_conf::W)."]
pub type HW_SYNC_CONF = crate::Reg<hw_sync_conf::HW_SYNC_CONF_SPEC>;
#[doc = "I2S TX hardware sync function configuration register"]
pub mod hw_sync_conf;
#[doc = "I2S TX hardware sync function configuration register\n\nRead-write, reset value `0`. Fields: [`R`](hw_sync_data::R), [`W`](hw_sync_data::W)."]
pub type HW_SYNC_DATA = crate::Reg<hw_sync_data::HW_SYNC_DATA_SPEC>;
#[doc = "I2S TX hardware sync function configuration register"]
pub mod hw_sync_data;
#[doc = "I2S TX status register\n\nRead-write, reset value `0`. Fields: [`R`](destination::R), [`W`](destination::W)."]
pub type DESTINATION = crate::Reg<destination::DESTINATION_SPEC>;
#[doc = "I2S TX status register"]
pub mod destination;
#[doc = "Clock gate register\n\nRead-write, reset value `0`. Fields: [`R`](clk_gate::R), [`W`](clk_gate::W)."]
pub type CLK_GATE = crate::Reg<clk_gate::CLK_GATE_SPEC>;
#[doc = "Clock gate register"]
pub mod clk_gate;
#[doc = "Version control register\n\nRead-write, reset value `0x0250_4030`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
