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
    #[doc = "0x00 - UHCI configuration register"]
    #[inline(always)]
    pub const fn conf0(self) -> CONF0 {
        unsafe { <CONF0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Raw interrupt status"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Masked interrupt status"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Interrupt enable bits"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Interrupt clear bits"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - UHCI configuration register"]
    #[inline(always)]
    pub const fn conf1(self) -> CONF1 {
        unsafe { <CONF1>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - UHCI receive status"]
    #[inline(always)]
    pub const fn state0(self) -> STATE0 {
        unsafe { <STATE0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - UHCI transmit status"]
    #[inline(always)]
    pub const fn state1(self) -> STATE1 {
        unsafe { <STATE1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Escape character configuration"]
    #[inline(always)]
    pub const fn escape_conf(self) -> ESCAPE_CONF {
        unsafe { <ESCAPE_CONF>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Timeout configuration"]
    #[inline(always)]
    pub const fn hung_conf(self) -> HUNG_CONF {
        unsafe { <HUNG_CONF>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - UHCI ACK number configuration"]
    #[inline(always)]
    pub const fn ack_num(self) -> ACK_NUM {
        unsafe { <ACK_NUM>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - UHCI packet header register"]
    #[inline(always)]
    pub const fn rx_head(self) -> RX_HEAD {
        unsafe { <RX_HEAD>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - UHCI quick send configuration register"]
    #[inline(always)]
    pub const fn quick_sent(self) -> QUICK_SENT {
        unsafe { <QUICK_SENT>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Q0 WORD0 quick send register"]
    #[inline(always)]
    pub const fn reg_q0_word0(self) -> REG_Q0_WORD0 {
        unsafe { <REG_Q0_WORD0>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Q0 WORD1 quick send register"]
    #[inline(always)]
    pub const fn reg_q0_word1(self) -> REG_Q0_WORD1 {
        unsafe { <REG_Q0_WORD1>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Q1 WORD0 quick send register"]
    #[inline(always)]
    pub const fn reg_q1_word0(self) -> REG_Q1_WORD0 {
        unsafe { <REG_Q1_WORD0>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Q1 WORD1 quick send register"]
    #[inline(always)]
    pub const fn reg_q1_word1(self) -> REG_Q1_WORD1 {
        unsafe { <REG_Q1_WORD1>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Q2 WORD0 quick send register"]
    #[inline(always)]
    pub const fn reg_q2_word0(self) -> REG_Q2_WORD0 {
        unsafe { <REG_Q2_WORD0>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Q2 WORD1 quick send register"]
    #[inline(always)]
    pub const fn reg_q2_word1(self) -> REG_Q2_WORD1 {
        unsafe { <REG_Q2_WORD1>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Q3 WORD0 quick send register"]
    #[inline(always)]
    pub const fn reg_q3_word0(self) -> REG_Q3_WORD0 {
        unsafe { <REG_Q3_WORD0>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Q3 WORD1 quick send register"]
    #[inline(always)]
    pub const fn reg_q3_word1(self) -> REG_Q3_WORD1 {
        unsafe { <REG_Q3_WORD1>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Q4 WORD0 quick send register"]
    #[inline(always)]
    pub const fn reg_q4_word0(self) -> REG_Q4_WORD0 {
        unsafe { <REG_Q4_WORD0>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Q4 WORD1 quick send register"]
    #[inline(always)]
    pub const fn reg_q4_word1(self) -> REG_Q4_WORD1 {
        unsafe { <REG_Q4_WORD1>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Q5 WORD0 quick send register"]
    #[inline(always)]
    pub const fn reg_q5_word0(self) -> REG_Q5_WORD0 {
        unsafe { <REG_Q5_WORD0>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - Q5 WORD1 quick send register"]
    #[inline(always)]
    pub const fn reg_q5_word1(self) -> REG_Q5_WORD1 {
        unsafe { <REG_Q5_WORD1>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - Q6 WORD0 quick send register"]
    #[inline(always)]
    pub const fn reg_q6_word0(self) -> REG_Q6_WORD0 {
        unsafe { <REG_Q6_WORD0>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - Q6 WORD1 quick register"]
    #[inline(always)]
    pub const fn reg_q6_word1(self) -> REG_Q6_WORD1 {
        unsafe { <REG_Q6_WORD1>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - Escape sequence configuration register 0"]
    #[inline(always)]
    pub const fn esc_conf0(self) -> ESC_CONF0 {
        unsafe { <ESC_CONF0>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - Escape sequence configuration register 1"]
    #[inline(always)]
    pub const fn esc_conf1(self) -> ESC_CONF1 {
        unsafe { <ESC_CONF1>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - Escape sequence configuration register 2"]
    #[inline(always)]
    pub const fn esc_conf2(self) -> ESC_CONF2 {
        unsafe { <ESC_CONF2>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - Escape sequence configuration register 3"]
    #[inline(always)]
    pub const fn esc_conf3(self) -> ESC_CONF3 {
        unsafe { <ESC_CONF3>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - Configuration register for packet length"]
    #[inline(always)]
    pub const fn pkt_thres(self) -> PKT_THRES {
        unsafe { <PKT_THRES>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - UHCI version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
}
#[doc = "UHCI configuration register\n\nRead-write, reset value `0x06fc`. Fields: [`R`](conf0::R), [`W`](conf0::W)."]
pub type CONF0 = crate::Reg<conf0::CONF0_SPEC>;
#[doc = "UHCI configuration register"]
pub mod conf0;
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
#[doc = "UHCI configuration register\n\nRead-write, reset value `0x33`. Fields: [`R`](conf1::R), [`W`](conf1::W)."]
pub type CONF1 = crate::Reg<conf1::CONF1_SPEC>;
#[doc = "UHCI configuration register"]
pub mod conf1;
#[doc = "UHCI receive status\n\nRead-only, reset value `0`. Fields: [`R`](state0::R)."]
pub type STATE0 = crate::Reg<state0::STATE0_SPEC>;
#[doc = "UHCI receive status"]
pub mod state0;
#[doc = "UHCI transmit status\n\nRead-only, reset value `0`. Fields: [`R`](state1::R)."]
pub type STATE1 = crate::Reg<state1::STATE1_SPEC>;
#[doc = "UHCI transmit status"]
pub mod state1;
#[doc = "Escape character configuration\n\nRead-write, reset value `0x33`. Fields: [`R`](escape_conf::R), [`W`](escape_conf::W)."]
pub type ESCAPE_CONF = crate::Reg<escape_conf::ESCAPE_CONF_SPEC>;
#[doc = "Escape character configuration"]
pub mod escape_conf;
#[doc = "Timeout configuration\n\nRead-write, reset value `0x0081_0810`. Fields: [`R`](hung_conf::R), [`W`](hung_conf::W)."]
pub type HUNG_CONF = crate::Reg<hung_conf::HUNG_CONF_SPEC>;
#[doc = "Timeout configuration"]
pub mod hung_conf;
#[doc = "UHCI ACK number configuration\n\nRead-write, reset value `0`. Fields: [`R`](ack_num::R), [`W`](ack_num::W)."]
pub type ACK_NUM = crate::Reg<ack_num::ACK_NUM_SPEC>;
#[doc = "UHCI ACK number configuration"]
pub mod ack_num;
#[doc = "UHCI packet header register\n\nRead-only, reset value `0`. Fields: [`R`](rx_head::R)."]
pub type RX_HEAD = crate::Reg<rx_head::RX_HEAD_SPEC>;
#[doc = "UHCI packet header register"]
pub mod rx_head;
#[doc = "UHCI quick send configuration register\n\nRead-write, reset value `0`. Fields: [`R`](quick_sent::R), [`W`](quick_sent::W)."]
pub type QUICK_SENT = crate::Reg<quick_sent::QUICK_SENT_SPEC>;
#[doc = "UHCI quick send configuration register"]
pub mod quick_sent;
#[doc = "Q0 WORD0 quick send register\n\nRead-write, reset value `0`. Fields: [`R`](reg_q0_word0::R), [`W`](reg_q0_word0::W)."]
pub type REG_Q0_WORD0 = crate::Reg<reg_q0_word0::REG_Q0_WORD0_SPEC>;
#[doc = "Q0 WORD0 quick send register"]
pub mod reg_q0_word0;
#[doc = "Q0 WORD1 quick send register\n\nRead-write, reset value `0`. Fields: [`R`](reg_q0_word1::R), [`W`](reg_q0_word1::W)."]
pub type REG_Q0_WORD1 = crate::Reg<reg_q0_word1::REG_Q0_WORD1_SPEC>;
#[doc = "Q0 WORD1 quick send register"]
pub mod reg_q0_word1;
#[doc = "Q1 WORD0 quick send register\n\nRead-write, reset value `0`. Fields: [`R`](reg_q1_word0::R), [`W`](reg_q1_word0::W)."]
pub type REG_Q1_WORD0 = crate::Reg<reg_q1_word0::REG_Q1_WORD0_SPEC>;
#[doc = "Q1 WORD0 quick send register"]
pub mod reg_q1_word0;
#[doc = "Q1 WORD1 quick send register\n\nRead-write, reset value `0`. Fields: [`R`](reg_q1_word1::R), [`W`](reg_q1_word1::W)."]
pub type REG_Q1_WORD1 = crate::Reg<reg_q1_word1::REG_Q1_WORD1_SPEC>;
#[doc = "Q1 WORD1 quick send register"]
pub mod reg_q1_word1;
#[doc = "Q2 WORD0 quick send register\n\nRead-write, reset value `0`. Fields: [`R`](reg_q2_word0::R), [`W`](reg_q2_word0::W)."]
pub type REG_Q2_WORD0 = crate::Reg<reg_q2_word0::REG_Q2_WORD0_SPEC>;
#[doc = "Q2 WORD0 quick send register"]
pub mod reg_q2_word0;
#[doc = "Q2 WORD1 quick send register\n\nRead-write, reset value `0`. Fields: [`R`](reg_q2_word1::R), [`W`](reg_q2_word1::W)."]
pub type REG_Q2_WORD1 = crate::Reg<reg_q2_word1::REG_Q2_WORD1_SPEC>;
#[doc = "Q2 WORD1 quick send register"]
pub mod reg_q2_word1;
#[doc = "Q3 WORD0 quick send register\n\nRead-write, reset value `0`. Fields: [`R`](reg_q3_word0::R), [`W`](reg_q3_word0::W)."]
pub type REG_Q3_WORD0 = crate::Reg<reg_q3_word0::REG_Q3_WORD0_SPEC>;
#[doc = "Q3 WORD0 quick send register"]
pub mod reg_q3_word0;
#[doc = "Q3 WORD1 quick send register\n\nRead-write, reset value `0`. Fields: [`R`](reg_q3_word1::R), [`W`](reg_q3_word1::W)."]
pub type REG_Q3_WORD1 = crate::Reg<reg_q3_word1::REG_Q3_WORD1_SPEC>;
#[doc = "Q3 WORD1 quick send register"]
pub mod reg_q3_word1;
#[doc = "Q4 WORD0 quick send register\n\nRead-write, reset value `0`. Fields: [`R`](reg_q4_word0::R), [`W`](reg_q4_word0::W)."]
pub type REG_Q4_WORD0 = crate::Reg<reg_q4_word0::REG_Q4_WORD0_SPEC>;
#[doc = "Q4 WORD0 quick send register"]
pub mod reg_q4_word0;
#[doc = "Q4 WORD1 quick send register\n\nRead-write, reset value `0`. Fields: [`R`](reg_q4_word1::R), [`W`](reg_q4_word1::W)."]
pub type REG_Q4_WORD1 = crate::Reg<reg_q4_word1::REG_Q4_WORD1_SPEC>;
#[doc = "Q4 WORD1 quick send register"]
pub mod reg_q4_word1;
#[doc = "Q5 WORD0 quick send register\n\nRead-write, reset value `0`. Fields: [`R`](reg_q5_word0::R), [`W`](reg_q5_word0::W)."]
pub type REG_Q5_WORD0 = crate::Reg<reg_q5_word0::REG_Q5_WORD0_SPEC>;
#[doc = "Q5 WORD0 quick send register"]
pub mod reg_q5_word0;
#[doc = "Q5 WORD1 quick send register\n\nRead-write, reset value `0`. Fields: [`R`](reg_q5_word1::R), [`W`](reg_q5_word1::W)."]
pub type REG_Q5_WORD1 = crate::Reg<reg_q5_word1::REG_Q5_WORD1_SPEC>;
#[doc = "Q5 WORD1 quick send register"]
pub mod reg_q5_word1;
#[doc = "Q6 WORD0 quick send register\n\nRead-write, reset value `0`. Fields: [`R`](reg_q6_word0::R), [`W`](reg_q6_word0::W)."]
pub type REG_Q6_WORD0 = crate::Reg<reg_q6_word0::REG_Q6_WORD0_SPEC>;
#[doc = "Q6 WORD0 quick send register"]
pub mod reg_q6_word0;
#[doc = "Q6 WORD1 quick register\n\nRead-write, reset value `0`. Fields: [`R`](reg_q6_word1::R), [`W`](reg_q6_word1::W)."]
pub type REG_Q6_WORD1 = crate::Reg<reg_q6_word1::REG_Q6_WORD1_SPEC>;
#[doc = "Q6 WORD1 quick register"]
pub mod reg_q6_word1;
#[doc = "Escape sequence configuration register 0\n\nRead-write, reset value `0x00dc_dbc0`. Fields: [`R`](esc_conf0::R), [`W`](esc_conf0::W)."]
pub type ESC_CONF0 = crate::Reg<esc_conf0::ESC_CONF0_SPEC>;
#[doc = "Escape sequence configuration register 0"]
pub mod esc_conf0;
#[doc = "Escape sequence configuration register 1\n\nRead-write, reset value `0x00dd_dbdb`. Fields: [`R`](esc_conf1::R), [`W`](esc_conf1::W)."]
pub type ESC_CONF1 = crate::Reg<esc_conf1::ESC_CONF1_SPEC>;
#[doc = "Escape sequence configuration register 1"]
pub mod esc_conf1;
#[doc = "Escape sequence configuration register 2\n\nRead-write, reset value `0x00de_db11`. Fields: [`R`](esc_conf2::R), [`W`](esc_conf2::W)."]
pub type ESC_CONF2 = crate::Reg<esc_conf2::ESC_CONF2_SPEC>;
#[doc = "Escape sequence configuration register 2"]
pub mod esc_conf2;
#[doc = "Escape sequence configuration register 3\n\nRead-write, reset value `0x00df_db13`. Fields: [`R`](esc_conf3::R), [`W`](esc_conf3::W)."]
pub type ESC_CONF3 = crate::Reg<esc_conf3::ESC_CONF3_SPEC>;
#[doc = "Escape sequence configuration register 3"]
pub mod esc_conf3;
#[doc = "Configuration register for packet length\n\nRead-write, reset value `0x80`. Fields: [`R`](pkt_thres::R), [`W`](pkt_thres::W)."]
pub type PKT_THRES = crate::Reg<pkt_thres::PKT_THRES_SPEC>;
#[doc = "Configuration register for packet length"]
pub mod pkt_thres;
pub use crate::aes::{date, DATE};
