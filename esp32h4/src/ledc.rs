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
    #[doc = "0x00..0xa0 - Cluster CH%s, containing CH?_CONF0, CH?_HPOINT, CH?_DUTY, CH?_CONF1, CH?_DUTY_R"]
    #[inline(always)]
    pub const fn ch(self, n: usize) -> CH {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <CH>::from_ptr(self.ptr.wrapping_add(0 + n * 20).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0xa0 - Cluster CH%s, containing CH?_CONF0, CH?_HPOINT, CH?_DUTY, CH?_CONF1, CH?_DUTY_R"]
    #[inline(always)]
    pub fn ch_iter(self) -> crate::ArrayIter<CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 20, 8) }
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
    #[doc = "0xc0 - Interrupt raw status register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - Interrupt masked status register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - Interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - Interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0x100..0x120 - Ledc ch%s fade config register."]
    #[inline(always)]
    pub const fn ch_fade_conf(self, n: usize) -> CH_FADE_CONF {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <CH_FADE_CONF>::from_ptr(self.ptr.wrapping_add(256 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x100..0x120 - Ledc ch%s fade config register."]
    #[inline(always)]
    pub fn ch_fade_conf_iter(self) -> crate::ArrayIter<CH_FADE_CONF> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(256), 4, 8) }
    }
    #[doc = "0x120 - Ledc event task enable bit register0."]
    #[inline(always)]
    pub const fn evt_task_en0(self) -> EVT_TASK_EN0 {
        unsafe { <EVT_TASK_EN0>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - Ledc event task enable bit register1."]
    #[inline(always)]
    pub const fn evt_task_en1(self) -> EVT_TASK_EN1 {
        unsafe { <EVT_TASK_EN1>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - Ledc event task enable bit register2."]
    #[inline(always)]
    pub const fn evt_task_en2(self) -> EVT_TASK_EN2 {
        unsafe { <EVT_TASK_EN2>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x140..0x150 - Ledc timer%s compare value register."]
    #[inline(always)]
    pub const fn timer_cmp(self, n: usize) -> TIMER_CMP {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <TIMER_CMP>::from_ptr(self.ptr.wrapping_add(320 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x140..0x150 - Ledc timer%s compare value register."]
    #[inline(always)]
    pub fn timer_cmp_iter(self) -> crate::ArrayIter<TIMER_CMP> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(320), 4, 4) }
    }
    #[doc = "0x150..0x160 - Ledc timer%s captured count value register."]
    #[inline(always)]
    pub const fn timer_cnt_cap(self, n: usize) -> TIMER_CNT_CAP {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <TIMER_CNT_CAP>::from_ptr(self.ptr.wrapping_add(336 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x150..0x160 - Ledc timer%s captured count value register."]
    #[inline(always)]
    pub fn timer_cnt_cap_iter(self) -> crate::ArrayIter<TIMER_CNT_CAP> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(336), 4, 4) }
    }
    #[doc = "0x170 - LEDC global configuration register"]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - LEDC channel power up configuration register"]
    #[inline(always)]
    pub const fn ch_power_up_conf(self) -> CH_POWER_UP_CONF {
        unsafe { <CH_POWER_UP_CONF>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - LEDC timer power up configuration register"]
    #[inline(always)]
    pub const fn timer_power_up_conf(self) -> TIMER_POWER_UP_CONF {
        unsafe { <TIMER_POWER_UP_CONF>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x400..0x420 - LEDC channel %s fade parameter register"]
    #[inline(always)]
    pub const fn ch_fade_param(self, n: usize) -> CH_FADE_PARAM {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <CH_FADE_PARAM>::from_ptr(self.ptr.wrapping_add(1024 + n * 64).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x400..0x420 - LEDC channel %s fade parameter register"]
    #[inline(always)]
    pub fn ch_fade_param_iter(self) -> crate::ArrayIter<CH_FADE_PARAM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1024), 64, 8) }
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
#[doc = "Interrupt raw status register\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Interrupt raw status register"]
pub mod int_raw;
#[doc = "Interrupt masked status register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Interrupt masked status register"]
pub mod int_st;
#[doc = "Interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Interrupt enable register"]
pub mod int_ena;
#[doc = "Interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Interrupt clear register"]
pub mod int_clr;
#[doc = "Ledc ch%s fade config register.\n\nWrite-only, reset value `0`. Fields: [`W`](ch_fade_conf::W)."]
pub type CH_FADE_CONF = crate::Reg<ch_fade_conf::CH_FADE_CONF_SPEC>;
#[doc = "Ledc ch%s fade config register."]
pub mod ch_fade_conf;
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
#[doc = "Ledc timer%s captured count value register.\n\nRead-only, reset value `0`. Fields: [`R`](timer_cnt_cap::R)."]
pub type TIMER_CNT_CAP = crate::Reg<timer_cnt_cap::TIMER_CNT_CAP_SPEC>;
#[doc = "Ledc timer%s captured count value register."]
pub mod timer_cnt_cap;
#[doc = "LEDC global configuration register\n\nRead-write, reset value `0`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = "LEDC global configuration register"]
pub mod conf;
#[doc = "LEDC channel power up configuration register\n\nRead-write, reset value `0x01`. Fields: [`R`](ch_power_up_conf::R), [`W`](ch_power_up_conf::W)."]
pub type CH_POWER_UP_CONF = crate::Reg<ch_power_up_conf::CH_POWER_UP_CONF_SPEC>;
#[doc = "LEDC channel power up configuration register"]
pub mod ch_power_up_conf;
#[doc = "LEDC timer power up configuration register\n\nRead-write, reset value `0x01`. Fields: [`R`](timer_power_up_conf::R), [`W`](timer_power_up_conf::W)."]
pub type TIMER_POWER_UP_CONF = crate::Reg<timer_power_up_conf::TIMER_POWER_UP_CONF_SPEC>;
#[doc = "LEDC timer power up configuration register"]
pub mod timer_power_up_conf;
pub use crate::dma::{date, DATE};
#[doc = "LEDC channel %s fade parameter register\n\nRead-write, reset value `0`. Fields: [`R`](ch_fade_param::R), [`W`](ch_fade_param::W)."]
pub type CH_FADE_PARAM = crate::Reg<ch_fade_param::CH_FADE_PARAM_SPEC>;
#[doc = "LEDC channel %s fade parameter register"]
pub mod ch_fade_param;
