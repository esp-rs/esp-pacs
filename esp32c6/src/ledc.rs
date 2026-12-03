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
    #[doc = "0x00..0x78 - Cluster CH%s, containing CH?_CONF0, CH?_HPOINT, CH?_DUTY, CH?_CONF1, CH?_DUTY_R"]
    #[inline(always)]
    pub const fn ch(self, n: usize) -> CH {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <CH>::from_ptr(self.ptr.wrapping_add(0 + n * 20).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x78 - Cluster CH%s, containing CH?_CONF0, CH?_HPOINT, CH?_DUTY, CH?_CONF1, CH?_DUTY_R"]
    #[inline(always)]
    pub fn ch_iter(self) -> crate::ArrayIter<CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 20, 6) }
    }
    #[doc = "0xa0..0xc0 - Cluster TIMER%s, containing TIMER?_CONF, TIMER?_VALUE"]
    #[inline(always)]
    pub const fn timer(self, n: usize) -> TIMER {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <TIMER>::from_ptr(self.ptr.wrapping_add(160 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xa0..0xc0 - Cluster TIMER%s, containing TIMER?_CONF, TIMER?_VALUE"]
    #[inline(always)]
    pub fn timer_iter(self) -> crate::ArrayIter<TIMER> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(160), 8, 4) }
    }
    #[doc = "0xc0 - Raw interrupt status"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - Masked interrupt status"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - Interrupt enable bits"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - Interrupt clear bits"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0x100..0x118 - Ledc ch%s gamma ram write register."]
    #[inline(always)]
    pub const fn ch_gamma_wr(self, n: usize) -> CH_GAMMA_WR {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <CH_GAMMA_WR>::from_ptr(self.ptr.wrapping_add(256 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x100..0x118 - Ledc ch%s gamma ram write register."]
    #[inline(always)]
    pub fn ch_gamma_wr_iter(self) -> crate::ArrayIter<CH_GAMMA_WR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(256), 16, 6) }
    }
    #[doc = "0x104..0x11c - Ledc ch%s gamma ram write address register."]
    #[inline(always)]
    pub const fn ch_gamma_wr_addr(self, n: usize) -> CH_GAMMA_WR_ADDR {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <CH_GAMMA_WR_ADDR>::from_ptr(self.ptr.wrapping_add(260 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x104..0x11c - Ledc ch%s gamma ram write address register."]
    #[inline(always)]
    pub fn ch_gamma_wr_addr_iter(self) -> crate::ArrayIter<CH_GAMMA_WR_ADDR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(260), 16, 6) }
    }
    #[doc = "0x108..0x120 - Ledc ch%s gamma ram read address register."]
    #[inline(always)]
    pub const fn ch_gamma_rd_addr(self, n: usize) -> CH_GAMMA_RD_ADDR {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <CH_GAMMA_RD_ADDR>::from_ptr(self.ptr.wrapping_add(264 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x108..0x120 - Ledc ch%s gamma ram read address register."]
    #[inline(always)]
    pub fn ch_gamma_rd_addr_iter(self) -> crate::ArrayIter<CH_GAMMA_RD_ADDR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(264), 16, 6) }
    }
    #[doc = "0x10c..0x124 - Ledc ch%s gamma ram read data register."]
    #[inline(always)]
    pub const fn ch_gamma_rd_data(self, n: usize) -> CH_GAMMA_RD_DATA {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <CH_GAMMA_RD_DATA>::from_ptr(self.ptr.wrapping_add(268 + n * 16).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x10c..0x124 - Ledc ch%s gamma ram read data register."]
    #[inline(always)]
    pub fn ch_gamma_rd_data_iter(self) -> crate::ArrayIter<CH_GAMMA_RD_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(268), 16, 6) }
    }
    #[doc = "0x180..0x198 - Ledc ch%s gamma config register."]
    #[inline(always)]
    pub const fn ch_gamma_conf(self, n: usize) -> CH_GAMMA_CONF {
        #[allow(clippy::no_effect)]
        [(); 6][n];
        unsafe { <CH_GAMMA_CONF>::from_ptr(self.ptr.wrapping_add(384 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x180..0x198 - Ledc ch%s gamma config register."]
    #[inline(always)]
    pub fn ch_gamma_conf_iter(self) -> crate::ArrayIter<CH_GAMMA_CONF> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(384), 4, 6) }
    }
    #[doc = "0x1a0 - Ledc event task enable bit register0."]
    #[inline(always)]
    pub const fn evt_task_en0(self) -> EVT_TASK_EN0 {
        unsafe { <EVT_TASK_EN0>::from_ptr(self.ptr.wrapping_add(416).cast()) }
    }
    #[doc = "0x1a4 - Ledc event task enable bit register1."]
    #[inline(always)]
    pub const fn evt_task_en1(self) -> EVT_TASK_EN1 {
        unsafe { <EVT_TASK_EN1>::from_ptr(self.ptr.wrapping_add(420).cast()) }
    }
    #[doc = "0x1a8 - Ledc event task enable bit register2."]
    #[inline(always)]
    pub const fn evt_task_en2(self) -> EVT_TASK_EN2 {
        unsafe { <EVT_TASK_EN2>::from_ptr(self.ptr.wrapping_add(424).cast()) }
    }
    #[doc = "0x1b0..0x1c0 - Ledc timer%s compare value register."]
    #[inline(always)]
    pub const fn timer_cmp(self, n: usize) -> TIMER_CMP {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <TIMER_CMP>::from_ptr(self.ptr.wrapping_add(432 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1b0..0x1c0 - Ledc timer%s compare value register."]
    #[inline(always)]
    pub fn timer_cmp_iter(self) -> crate::ArrayIter<TIMER_CMP> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(432), 4, 4) }
    }
    #[doc = "0x1c0..0x1d0 - Ledc timer%s count value capture register."]
    #[inline(always)]
    pub const fn timer_cnt_cap(self, n: usize) -> TIMER_CNT_CAP {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <TIMER_CNT_CAP>::from_ptr(self.ptr.wrapping_add(448 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1c0..0x1d0 - Ledc timer%s count value capture register."]
    #[inline(always)]
    pub fn timer_cnt_cap_iter(self) -> crate::ArrayIter<TIMER_CNT_CAP> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(448), 4, 4) }
    }
    #[doc = "0x1f0 - Global ledc configuration register"]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(496).cast()) }
    }
    #[doc = "0x1fc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
}
#[doc = "Cluster CH%s, containing CH?_CONF0, CH?_HPOINT, CH?_DUTY, CH?_CONF1, CH?_DUTY_R"]
pub use self::ch::CH;
#[doc = r"Cluster"]
#[doc = "Cluster CH%s, containing CH?_CONF0, CH?_HPOINT, CH?_DUTY, CH?_CONF1, CH?_DUTY_R"]
pub mod ch;
#[doc = "Cluster TIMER%s, containing TIMER?_CONF, TIMER?_VALUE"]
pub use self::timer::TIMER;
#[doc = r"Cluster"]
#[doc = "Cluster TIMER%s, containing TIMER?_CONF, TIMER?_VALUE"]
pub mod timer;
#[doc = "Raw interrupt status\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Raw interrupt status"]
pub mod int_raw;
#[doc = "Masked interrupt status\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Masked interrupt status"]
pub mod int_st;
#[doc = "Interrupt enable bits\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Interrupt enable bits"]
pub mod int_ena;
#[doc = "Interrupt clear bits\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Interrupt clear bits"]
pub mod int_clr;
#[doc = "Ledc ch%s gamma ram write register.\n\nRead-write, reset value `0`. Fields: [`R`](ch_gamma_wr::R), [`W`](ch_gamma_wr::W)."]
pub type CH_GAMMA_WR = crate::Reg<ch_gamma_wr::CH_GAMMA_WR_SPEC>;
#[doc = "Ledc ch%s gamma ram write register."]
pub mod ch_gamma_wr;
#[doc = "Ledc ch%s gamma ram write address register.\n\nRead-write, reset value `0`. Fields: [`R`](ch_gamma_wr_addr::R), [`W`](ch_gamma_wr_addr::W)."]
pub type CH_GAMMA_WR_ADDR = crate::Reg<ch_gamma_wr_addr::CH_GAMMA_WR_ADDR_SPEC>;
#[doc = "Ledc ch%s gamma ram write address register."]
pub mod ch_gamma_wr_addr;
#[doc = "Ledc ch%s gamma ram read address register.\n\nRead-write, reset value `0`. Fields: [`R`](ch_gamma_rd_addr::R), [`W`](ch_gamma_rd_addr::W)."]
pub type CH_GAMMA_RD_ADDR = crate::Reg<ch_gamma_rd_addr::CH_GAMMA_RD_ADDR_SPEC>;
#[doc = "Ledc ch%s gamma ram read address register."]
pub mod ch_gamma_rd_addr;
#[doc = "Ledc ch%s gamma ram read data register.\n\nRead-only, reset value `0`. Fields: [`R`](ch_gamma_rd_data::R)."]
pub type CH_GAMMA_RD_DATA = crate::Reg<ch_gamma_rd_data::CH_GAMMA_RD_DATA_SPEC>;
#[doc = "Ledc ch%s gamma ram read data register."]
pub mod ch_gamma_rd_data;
#[doc = "Ledc ch%s gamma config register.\n\nRead-write, reset value `0`. Fields: [`R`](ch_gamma_conf::R), [`W`](ch_gamma_conf::W)."]
pub type CH_GAMMA_CONF = crate::Reg<ch_gamma_conf::CH_GAMMA_CONF_SPEC>;
#[doc = "Ledc ch%s gamma config register."]
pub mod ch_gamma_conf;
#[doc = "Ledc event task enable bit register0.\n\nRead-write, reset value `0`. Fields: [`R`](evt_task_en0::R), [`W`](evt_task_en0::W)."]
pub type EVT_TASK_EN0 = crate::Reg<evt_task_en0::EVT_TASK_EN0_SPEC>;
#[doc = "Ledc event task enable bit register0."]
pub mod evt_task_en0;
#[doc = "Ledc event task enable bit register1.\n\nRead-write, reset value `0`. Fields: [`R`](evt_task_en1::R), [`W`](evt_task_en1::W)."]
pub type EVT_TASK_EN1 = crate::Reg<evt_task_en1::EVT_TASK_EN1_SPEC>;
#[doc = "Ledc event task enable bit register1."]
pub mod evt_task_en1;
#[doc = "Ledc event task enable bit register2.\n\nRead-write, reset value `0`. Fields: [`R`](evt_task_en2::R), [`W`](evt_task_en2::W)."]
pub type EVT_TASK_EN2 = crate::Reg<evt_task_en2::EVT_TASK_EN2_SPEC>;
#[doc = "Ledc event task enable bit register2."]
pub mod evt_task_en2;
#[doc = "Ledc timer%s compare value register.\n\nRead-write, reset value `0`. Fields: [`R`](timer_cmp::R), [`W`](timer_cmp::W)."]
pub type TIMER_CMP = crate::Reg<timer_cmp::TIMER_CMP_SPEC>;
#[doc = "Ledc timer%s compare value register."]
pub mod timer_cmp;
#[doc = "Ledc timer%s count value capture register.\n\nRead-only, reset value `0`. Fields: [`R`](timer_cnt_cap::R)."]
pub type TIMER_CNT_CAP = crate::Reg<timer_cnt_cap::TIMER_CNT_CAP_SPEC>;
#[doc = "Ledc timer%s count value capture register."]
pub mod timer_cnt_cap;
#[doc = "Global ledc configuration register\n\nRead-write, reset value `0`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = "Global ledc configuration register"]
pub mod conf;
pub use crate::aes::{date, DATE};
