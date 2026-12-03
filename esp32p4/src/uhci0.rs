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
    #[doc = "0x00 - UHCI Configuration Register0"]
    #[inline(always)]
    pub const fn conf0(self) -> CONF0 {
        unsafe { <CONF0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - UHCI Interrupt Raw Register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - UHCI Interrupt Status Register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - UHCI Interrupt Enable Register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - UHCI Interrupt Clear Register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - UHCI Configuration Register1"]
    #[inline(always)]
    pub const fn conf1(self) -> CONF1 {
        unsafe { <CONF1>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - UHCI Receive Status Register"]
    #[inline(always)]
    pub const fn state0(self) -> STATE0 {
        unsafe { <STATE0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - UHCI Transmit Status Register"]
    #[inline(always)]
    pub const fn state1(self) -> STATE1 {
        unsafe { <STATE1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - UHCI Escapes Configuration Register0"]
    #[inline(always)]
    pub const fn escape_conf(self) -> ESCAPE_CONF {
        unsafe { <ESCAPE_CONF>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - UHCI Hung Configuration Register0"]
    #[inline(always)]
    pub const fn hung_conf(self) -> HUNG_CONF {
        unsafe { <HUNG_CONF>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - UHCI Ack Value Configuration Register0"]
    #[inline(always)]
    pub const fn ack_num(self) -> ACK_NUM {
        unsafe { <ACK_NUM>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - UHCI Head Register"]
    #[inline(always)]
    pub const fn rx_head(self) -> RX_HEAD {
        unsafe { <RX_HEAD>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - UCHI Quick send Register"]
    #[inline(always)]
    pub const fn quick_sent(self) -> QUICK_SENT {
        unsafe { <QUICK_SENT>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34..0x6c - Cluster REG_Q%s, containing REG_Q?_WORD0, REG_Q?_WORD1"]
    #[inline(always)]
    pub const fn reg_q(self, n: usize) -> REG_Q {
        #[allow(clippy::no_effect)]
        [(); 7][n];
        unsafe { <REG_Q>::from_ptr(self.ptr.wrapping_add(52 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x34..0x6c - Cluster REG_Q%s, containing REG_Q?_WORD0, REG_Q?_WORD1"]
    #[inline(always)]
    pub fn reg_q_iter(self) -> crate::ArrayIter<REG_Q> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(52), 8, 7) }
    }
    #[doc = "0x6c..0x7c - UHCI Escapes Sequence Configuration Register%s"]
    #[inline(always)]
    pub const fn esc_conf(self, n: usize) -> ESC_CONF {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <ESC_CONF>::from_ptr(self.ptr.wrapping_add(108 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x6c..0x7c - UHCI Escapes Sequence Configuration Register%s"]
    #[inline(always)]
    pub fn esc_conf_iter(self) -> crate::ArrayIter<ESC_CONF> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(108), 4, 4) }
    }
    #[doc = "0x7c - UCHI Packet Length Configuration Register"]
    #[inline(always)]
    pub const fn pkt_thres(self) -> PKT_THRES {
        unsafe { <PKT_THRES>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - UHCI Version Register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
}
#[doc = "UHCI Configuration Register0\n\nRead-write, reset value `0x06fc`. Fields: [`R`](conf0::R), [`W`](conf0::W)."]
pub type CONF0 = crate::Reg<conf0::CONF0_SPEC>;
#[doc = "UHCI Configuration Register0"]
pub mod conf0;
#[doc = "UHCI Interrupt Raw Register\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "UHCI Interrupt Raw Register"]
pub mod int_raw;
#[doc = "UHCI Interrupt Status Register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "UHCI Interrupt Status Register"]
pub mod int_st;
#[doc = "UHCI Interrupt Enable Register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "UHCI Interrupt Enable Register"]
pub mod int_ena;
#[doc = "UHCI Interrupt Clear Register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "UHCI Interrupt Clear Register"]
pub mod int_clr;
#[doc = "UHCI Configuration Register1\n\nRead-write, reset value `0x33`. Fields: [`R`](conf1::R), [`W`](conf1::W)."]
pub type CONF1 = crate::Reg<conf1::CONF1_SPEC>;
#[doc = "UHCI Configuration Register1"]
pub mod conf1;
#[doc = "UHCI Receive Status Register\n\nRead-only, reset value `0`. Fields: [`R`](state0::R)."]
pub type STATE0 = crate::Reg<state0::STATE0_SPEC>;
#[doc = "UHCI Receive Status Register"]
pub mod state0;
#[doc = "UHCI Transmit Status Register\n\nRead-only, reset value `0`. Fields: [`R`](state1::R)."]
pub type STATE1 = crate::Reg<state1::STATE1_SPEC>;
#[doc = "UHCI Transmit Status Register"]
pub mod state1;
#[doc = "UHCI Escapes Configuration Register0\n\nRead-write, reset value `0x33`. Fields: [`R`](escape_conf::R), [`W`](escape_conf::W)."]
pub type ESCAPE_CONF = crate::Reg<escape_conf::ESCAPE_CONF_SPEC>;
#[doc = "UHCI Escapes Configuration Register0"]
pub mod escape_conf;
#[doc = "UHCI Hung Configuration Register0\n\nRead-write, reset value `0x0081_0810`. Fields: [`R`](hung_conf::R), [`W`](hung_conf::W)."]
pub type HUNG_CONF = crate::Reg<hung_conf::HUNG_CONF_SPEC>;
#[doc = "UHCI Hung Configuration Register0"]
pub mod hung_conf;
#[doc = "UHCI Ack Value Configuration Register0\n\nRead-write, reset value `0`. Fields: [`R`](ack_num::R), [`W`](ack_num::W)."]
pub type ACK_NUM = crate::Reg<ack_num::ACK_NUM_SPEC>;
#[doc = "UHCI Ack Value Configuration Register0"]
pub mod ack_num;
#[doc = "UHCI Head Register\n\nRead-only, reset value `0`. Fields: [`R`](rx_head::R)."]
pub type RX_HEAD = crate::Reg<rx_head::RX_HEAD_SPEC>;
#[doc = "UHCI Head Register"]
pub mod rx_head;
#[doc = "UCHI Quick send Register\n\nRead-write, reset value `0`. Fields: [`R`](quick_sent::R), [`W`](quick_sent::W)."]
pub type QUICK_SENT = crate::Reg<quick_sent::QUICK_SENT_SPEC>;
#[doc = "UCHI Quick send Register"]
pub mod quick_sent;
#[doc = "Cluster REG_Q%s, containing REG_Q?_WORD0, REG_Q?_WORD1"]
pub use self::reg_q::REG_Q;
#[doc = r"Cluster"]
#[doc = "Cluster REG_Q%s, containing REG_Q?_WORD0, REG_Q?_WORD1"]
pub mod reg_q;
#[doc = "UHCI Escapes Sequence Configuration Register%s\n\nRead-write, reset value `0x00dc_dbc0`. Fields: [`R`](esc_conf::R), [`W`](esc_conf::W)."]
pub type ESC_CONF = crate::Reg<esc_conf::ESC_CONF_SPEC>;
#[doc = "UHCI Escapes Sequence Configuration Register%s"]
pub mod esc_conf;
#[doc = "UCHI Packet Length Configuration Register\n\nRead-write, reset value `0x80`. Fields: [`R`](pkt_thres::R), [`W`](pkt_thres::W)."]
pub type PKT_THRES = crate::Reg<pkt_thres::PKT_THRES_SPEC>;
#[doc = "UCHI Packet Length Configuration Register"]
pub mod pkt_thres;
#[doc = "UHCI Version Register\n\nRead-write, reset value `0x0220_1100`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "UHCI Version Register"]
pub mod date;
