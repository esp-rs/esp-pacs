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
    #[doc = "0x00 - zero det cfg reg"]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - protect time reg"]
    #[inline(always)]
    pub const fn filter_cnt(self) -> FILTER_CNT {
        unsafe { <FILTER_CNT>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - poll period time reg"]
    #[inline(always)]
    pub const fn poll_period(self) -> POLL_PERIOD {
        unsafe { <POLL_PERIOD>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - delay time reg"]
    #[inline(always)]
    pub const fn delay_event_time(self) -> DELAY_EVENT_TIME {
        unsafe { <DELAY_EVENT_TIME>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - zero det int ena"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - zero det int raw"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - zero det int clr"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - zero det int st"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - record timer reg"]
    #[inline(always)]
    pub const fn channel_1_timer0(self) -> CHANNEL_1_TIMER0 {
        unsafe { <CHANNEL_1_TIMER0>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - record timer reg"]
    #[inline(always)]
    pub const fn channel_1_timer1(self) -> CHANNEL_1_TIMER1 {
        unsafe { <CHANNEL_1_TIMER1>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - record timer reg"]
    #[inline(always)]
    pub const fn channel_2_timer0(self) -> CHANNEL_2_TIMER0 {
        unsafe { <CHANNEL_2_TIMER0>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - record timer reg"]
    #[inline(always)]
    pub const fn channel_2_timer1(self) -> CHANNEL_2_TIMER1 {
        unsafe { <CHANNEL_2_TIMER1>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - record timer reg"]
    #[inline(always)]
    pub const fn channel_3_timer0(self) -> CHANNEL_3_TIMER0 {
        unsafe { <CHANNEL_3_TIMER0>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - record timer reg"]
    #[inline(always)]
    pub const fn channel_3_timer1(self) -> CHANNEL_3_TIMER1 {
        unsafe { <CHANNEL_3_TIMER1>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - pad comp status reg"]
    #[inline(always)]
    pub const fn channel_status(self) -> CHANNEL_STATUS {
        unsafe { <CHANNEL_STATUS>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - pad comp cfg reg"]
    #[inline(always)]
    pub const fn pad_comp_cfg(self) -> PAD_COMP_CFG {
        unsafe { <PAD_COMP_CFG>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - zero det start configure register"]
    #[inline(always)]
    pub const fn start(self) -> START {
        unsafe { <START>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x3fc - zero det reg change date"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "zero det cfg reg\n\nRead-write, reset value `0x0050_1248`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = "zero det cfg reg"]
pub mod conf;
#[doc = "protect time reg\n\nRead-write, reset value `0xff`. Fields: [`R`](filter_cnt::R), [`W`](filter_cnt::W)."]
pub type FILTER_CNT = crate::Reg<filter_cnt::FILTER_CNT_SPEC>;
#[doc = "protect time reg"]
pub mod filter_cnt;
#[doc = "poll period time reg\n\nRead-write, reset value `0x0f`. Fields: [`R`](poll_period::R), [`W`](poll_period::W)."]
pub type POLL_PERIOD = crate::Reg<poll_period::POLL_PERIOD_SPEC>;
#[doc = "poll period time reg"]
pub mod poll_period;
#[doc = "delay time reg\n\nRead-write, reset value `0x0f`. Fields: [`R`](delay_event_time::R), [`W`](delay_event_time::W)."]
pub type DELAY_EVENT_TIME = crate::Reg<delay_event_time::DELAY_EVENT_TIME_SPEC>;
#[doc = "delay time reg"]
pub mod delay_event_time;
#[doc = "zero det int ena\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "zero det int ena"]
pub mod int_ena;
#[doc = "zero det int raw\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "zero det int raw"]
pub mod int_raw;
#[doc = "zero det int clr\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "zero det int clr"]
pub mod int_clr;
#[doc = "zero det int st\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "zero det int st"]
pub mod int_st;
#[doc = "record timer reg\n\nRead-only, reset value `0`. Fields: [`R`](channel_1_timer0::R)."]
pub type CHANNEL_1_TIMER0 = crate::Reg<channel_1_timer0::CHANNEL_1_TIMER0_SPEC>;
#[doc = "record timer reg"]
pub mod channel_1_timer0;
#[doc = "record timer reg\n\nRead-only, reset value `0`. Fields: [`R`](channel_1_timer1::R)."]
pub type CHANNEL_1_TIMER1 = crate::Reg<channel_1_timer1::CHANNEL_1_TIMER1_SPEC>;
#[doc = "record timer reg"]
pub mod channel_1_timer1;
#[doc = "record timer reg\n\nRead-only, reset value `0`. Fields: [`R`](channel_2_timer0::R)."]
pub type CHANNEL_2_TIMER0 = crate::Reg<channel_2_timer0::CHANNEL_2_TIMER0_SPEC>;
#[doc = "record timer reg"]
pub mod channel_2_timer0;
#[doc = "record timer reg\n\nRead-only, reset value `0`. Fields: [`R`](channel_2_timer1::R)."]
pub type CHANNEL_2_TIMER1 = crate::Reg<channel_2_timer1::CHANNEL_2_TIMER1_SPEC>;
#[doc = "record timer reg"]
pub mod channel_2_timer1;
#[doc = "record timer reg\n\nRead-only, reset value `0`. Fields: [`R`](channel_3_timer0::R)."]
pub type CHANNEL_3_TIMER0 = crate::Reg<channel_3_timer0::CHANNEL_3_TIMER0_SPEC>;
#[doc = "record timer reg"]
pub mod channel_3_timer0;
#[doc = "record timer reg\n\nRead-only, reset value `0`. Fields: [`R`](channel_3_timer1::R)."]
pub type CHANNEL_3_TIMER1 = crate::Reg<channel_3_timer1::CHANNEL_3_TIMER1_SPEC>;
#[doc = "record timer reg"]
pub mod channel_3_timer1;
#[doc = "pad comp status reg\n\nRead-only, reset value `0`. Fields: [`R`](channel_status::R)."]
pub type CHANNEL_STATUS = crate::Reg<channel_status::CHANNEL_STATUS_SPEC>;
#[doc = "pad comp status reg"]
pub mod channel_status;
#[doc = "pad comp cfg reg\n\nRead-write, reset value `0`. Fields: [`R`](pad_comp_cfg::R), [`W`](pad_comp_cfg::W)."]
pub type PAD_COMP_CFG = crate::Reg<pad_comp_cfg::PAD_COMP_CFG_SPEC>;
#[doc = "pad comp cfg reg"]
pub mod pad_comp_cfg;
#[doc = "zero det start configure register\n\nWrite-only, reset value `0`. Fields: [`W`](start::W)."]
pub type START = crate::Reg<start::START_SPEC>;
#[doc = "zero det start configure register"]
pub mod start;
#[doc = "zero det reg change date\n\nRead-write, reset value `0x0240_6180`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "zero det reg change date"]
pub mod date;
