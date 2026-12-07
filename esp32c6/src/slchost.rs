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
    #[doc = "0x10 - *******Description***********"]
    #[inline(always)]
    pub const fn func2_0(self) -> FUNC2_0 {
        unsafe { <FUNC2_0>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - *******Description***********"]
    #[inline(always)]
    pub const fn func2_1(self) -> FUNC2_1 {
        unsafe { <FUNC2_1>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x20 - *******Description***********"]
    #[inline(always)]
    pub const fn func2_2(self) -> FUNC2_2 {
        unsafe { <FUNC2_2>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x34 - *******Description***********"]
    #[inline(always)]
    pub const fn gpio_status0(self) -> GPIO_STATUS0 {
        unsafe { <GPIO_STATUS0>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - *******Description***********"]
    #[inline(always)]
    pub const fn gpio_status1(self) -> GPIO_STATUS1 {
        unsafe { <GPIO_STATUS1>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - *******Description***********"]
    #[inline(always)]
    pub const fn gpio_in0(self) -> GPIO_IN0 {
        unsafe { <GPIO_IN0>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - *******Description***********"]
    #[inline(always)]
    pub const fn gpio_in1(self) -> GPIO_IN1 {
        unsafe { <GPIO_IN1>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - *******Description***********"]
    #[inline(always)]
    pub const fn slc0host_token_rdata(self) -> SLC0HOST_TOKEN_RDATA {
        unsafe { <SLC0HOST_TOKEN_RDATA>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - *******Description***********"]
    #[inline(always)]
    pub const fn slc0_host_pf(self) -> SLC0_HOST_PF {
        unsafe { <SLC0_HOST_PF>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - *******Description***********"]
    #[inline(always)]
    pub const fn slc1_host_pf(self) -> SLC1_HOST_PF {
        unsafe { <SLC1_HOST_PF>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - *******Description***********"]
    #[inline(always)]
    pub const fn slc0host_int_raw(self) -> SLC0HOST_INT_RAW {
        unsafe { <SLC0HOST_INT_RAW>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - *******Description***********"]
    #[inline(always)]
    pub const fn slc1host_int_raw(self) -> SLC1HOST_INT_RAW {
        unsafe { <SLC1HOST_INT_RAW>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - *******Description***********"]
    #[inline(always)]
    pub const fn slc0host_int_st(self) -> SLC0HOST_INT_ST {
        unsafe { <SLC0HOST_INT_ST>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - *******Description***********"]
    #[inline(always)]
    pub const fn slc1host_int_st(self) -> SLC1HOST_INT_ST {
        unsafe { <SLC1HOST_INT_ST>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - *******Description***********"]
    #[inline(always)]
    pub const fn pkt_len(self) -> PKT_LEN {
        unsafe { <PKT_LEN>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - *******Description***********"]
    #[inline(always)]
    pub const fn state_w0(self) -> STATE_W0 {
        unsafe { <STATE_W0>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - *******Description***********"]
    #[inline(always)]
    pub const fn state_w1(self) -> STATE_W1 {
        unsafe { <STATE_W1>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - *******Description***********"]
    #[inline(always)]
    pub const fn conf_w0(self) -> CONF_W0 {
        unsafe { <CONF_W0>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - *******Description***********"]
    #[inline(always)]
    pub const fn conf_w1(self) -> CONF_W1 {
        unsafe { <CONF_W1>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - *******Description***********"]
    #[inline(always)]
    pub const fn conf_w2(self) -> CONF_W2 {
        unsafe { <CONF_W2>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - *******Description***********"]
    #[inline(always)]
    pub const fn conf_w3(self) -> CONF_W3 {
        unsafe { <CONF_W3>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - *******Description***********"]
    #[inline(always)]
    pub const fn conf_w4(self) -> CONF_W4 {
        unsafe { <CONF_W4>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - *******Description***********"]
    #[inline(always)]
    pub const fn conf_w5(self) -> CONF_W5 {
        unsafe { <CONF_W5>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - *******Description***********"]
    #[inline(always)]
    pub const fn win_cmd(self) -> WIN_CMD {
        unsafe { <WIN_CMD>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - *******Description***********"]
    #[inline(always)]
    pub const fn conf_w6(self) -> CONF_W6 {
        unsafe { <CONF_W6>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - *******Description***********"]
    #[inline(always)]
    pub const fn conf_w7(self) -> CONF_W7 {
        unsafe { <CONF_W7>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - *******Description***********"]
    #[inline(always)]
    pub const fn pkt_len0(self) -> PKT_LEN0 {
        unsafe { <PKT_LEN0>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - *******Description***********"]
    #[inline(always)]
    pub const fn pkt_len1(self) -> PKT_LEN1 {
        unsafe { <PKT_LEN1>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - *******Description***********"]
    #[inline(always)]
    pub const fn pkt_len2(self) -> PKT_LEN2 {
        unsafe { <PKT_LEN2>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - *******Description***********"]
    #[inline(always)]
    pub const fn conf_w8(self) -> CONF_W8 {
        unsafe { <CONF_W8>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - *******Description***********"]
    #[inline(always)]
    pub const fn conf_w9(self) -> CONF_W9 {
        unsafe { <CONF_W9>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - *******Description***********"]
    #[inline(always)]
    pub const fn conf_w10(self) -> CONF_W10 {
        unsafe { <CONF_W10>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - *******Description***********"]
    #[inline(always)]
    pub const fn conf_w11(self) -> CONF_W11 {
        unsafe { <CONF_W11>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - *******Description***********"]
    #[inline(always)]
    pub const fn conf_w12(self) -> CONF_W12 {
        unsafe { <CONF_W12>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - *******Description***********"]
    #[inline(always)]
    pub const fn conf_w13(self) -> CONF_W13 {
        unsafe { <CONF_W13>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - *******Description***********"]
    #[inline(always)]
    pub const fn conf_w14(self) -> CONF_W14 {
        unsafe { <CONF_W14>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - *******Description***********"]
    #[inline(always)]
    pub const fn conf_w15(self) -> CONF_W15 {
        unsafe { <CONF_W15>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - *******Description***********"]
    #[inline(always)]
    pub const fn check_sum0(self) -> CHECK_SUM0 {
        unsafe { <CHECK_SUM0>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - *******Description***********"]
    #[inline(always)]
    pub const fn check_sum1(self) -> CHECK_SUM1 {
        unsafe { <CHECK_SUM1>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - *******Description***********"]
    #[inline(always)]
    pub const fn slc1host_token_rdata(self) -> SLC1HOST_TOKEN_RDATA {
        unsafe { <SLC1HOST_TOKEN_RDATA>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - *******Description***********"]
    #[inline(always)]
    pub const fn slc0host_token_wdata(self) -> SLC0HOST_TOKEN_WDATA {
        unsafe { <SLC0HOST_TOKEN_WDATA>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - *******Description***********"]
    #[inline(always)]
    pub const fn slc1host_token_wdata(self) -> SLC1HOST_TOKEN_WDATA {
        unsafe { <SLC1HOST_TOKEN_WDATA>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - *******Description***********"]
    #[inline(always)]
    pub const fn token_con(self) -> TOKEN_CON {
        unsafe { <TOKEN_CON>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - *******Description***********"]
    #[inline(always)]
    pub const fn slc0host_int_clr(self) -> SLC0HOST_INT_CLR {
        unsafe { <SLC0HOST_INT_CLR>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - *******Description***********"]
    #[inline(always)]
    pub const fn slc1host_int_clr(self) -> SLC1HOST_INT_CLR {
        unsafe { <SLC1HOST_INT_CLR>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - *******Description***********"]
    #[inline(always)]
    pub const fn slc0host_func1_int_ena(self) -> SLC0HOST_FUNC1_INT_ENA {
        unsafe { <SLC0HOST_FUNC1_INT_ENA>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - *******Description***********"]
    #[inline(always)]
    pub const fn slc1host_func1_int_ena(self) -> SLC1HOST_FUNC1_INT_ENA {
        unsafe { <SLC1HOST_FUNC1_INT_ENA>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - *******Description***********"]
    #[inline(always)]
    pub const fn slc0host_func2_int_ena(self) -> SLC0HOST_FUNC2_INT_ENA {
        unsafe { <SLC0HOST_FUNC2_INT_ENA>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - *******Description***********"]
    #[inline(always)]
    pub const fn slc1host_func2_int_ena(self) -> SLC1HOST_FUNC2_INT_ENA {
        unsafe { <SLC1HOST_FUNC2_INT_ENA>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - *******Description***********"]
    #[inline(always)]
    pub const fn slc0host_int_ena(self) -> SLC0HOST_INT_ENA {
        unsafe { <SLC0HOST_INT_ENA>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - *******Description***********"]
    #[inline(always)]
    pub const fn slc1host_int_ena(self) -> SLC1HOST_INT_ENA {
        unsafe { <SLC1HOST_INT_ENA>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - *******Description***********"]
    #[inline(always)]
    pub const fn slc0host_rx_infor(self) -> SLC0HOST_RX_INFOR {
        unsafe { <SLC0HOST_RX_INFOR>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - *******Description***********"]
    #[inline(always)]
    pub const fn slc1host_rx_infor(self) -> SLC1HOST_RX_INFOR {
        unsafe { <SLC1HOST_RX_INFOR>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - *******Description***********"]
    #[inline(always)]
    pub const fn slc0host_len_wd(self) -> SLC0HOST_LEN_WD {
        unsafe { <SLC0HOST_LEN_WD>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - *******Description***********"]
    #[inline(always)]
    pub const fn slc_apbwin_wdata(self) -> SLC_APBWIN_WDATA {
        unsafe { <SLC_APBWIN_WDATA>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - *******Description***********"]
    #[inline(always)]
    pub const fn slc_apbwin_conf(self) -> SLC_APBWIN_CONF {
        unsafe { <SLC_APBWIN_CONF>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - *******Description***********"]
    #[inline(always)]
    pub const fn slc_apbwin_rdata(self) -> SLC_APBWIN_RDATA {
        unsafe { <SLC_APBWIN_RDATA>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - *******Description***********"]
    #[inline(always)]
    pub const fn rdclr0(self) -> RDCLR0 {
        unsafe { <RDCLR0>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - *******Description***********"]
    #[inline(always)]
    pub const fn rdclr1(self) -> RDCLR1 {
        unsafe { <RDCLR1>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - *******Description***********"]
    #[inline(always)]
    pub const fn slc0host_int_ena1(self) -> SLC0HOST_INT_ENA1 {
        unsafe { <SLC0HOST_INT_ENA1>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - *******Description***********"]
    #[inline(always)]
    pub const fn slc1host_int_ena1(self) -> SLC1HOST_INT_ENA1 {
        unsafe { <SLC1HOST_INT_ENA1>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x178 - *******Description***********"]
    #[inline(always)]
    pub const fn slchostdate(self) -> SLCHOSTDATE {
        unsafe { <SLCHOSTDATE>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - *******Description***********"]
    #[inline(always)]
    pub const fn slchostid(self) -> SLCHOSTID {
        unsafe { <SLCHOSTID>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x1f0 - *******Description***********"]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(496).cast()) }
    }
    #[doc = "0x1f4 - *******Description***********"]
    #[inline(always)]
    pub const fn inf_st(self) -> INF_ST {
        unsafe { <INF_ST>::from_ptr(self.ptr.wrapping_add(500).cast()) }
    }
}
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](func2_0::R), [`W`](func2_0::W)."]
pub type FUNC2_0 = crate::Reg<func2_0::FUNC2_0_SPEC>;
#[doc = "*******Description***********"]
pub mod func2_0;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](func2_1::R), [`W`](func2_1::W)."]
pub type FUNC2_1 = crate::Reg<func2_1::FUNC2_1_SPEC>;
#[doc = "*******Description***********"]
pub mod func2_1;
#[doc = "*******Description***********\n\nRead-write, reset value `0x01`. Fields: [`R`](func2_2::R), [`W`](func2_2::W)."]
pub type FUNC2_2 = crate::Reg<func2_2::FUNC2_2_SPEC>;
#[doc = "*******Description***********"]
pub mod func2_2;
#[doc = "*******Description***********\n\nRead-only, reset value `0`. Fields: [`R`](gpio_status0::R)."]
pub type GPIO_STATUS0 = crate::Reg<gpio_status0::GPIO_STATUS0_SPEC>;
#[doc = "*******Description***********"]
pub mod gpio_status0;
#[doc = "*******Description***********\n\nRead-only, reset value `0`. Fields: [`R`](gpio_status1::R)."]
pub type GPIO_STATUS1 = crate::Reg<gpio_status1::GPIO_STATUS1_SPEC>;
#[doc = "*******Description***********"]
pub mod gpio_status1;
#[doc = "*******Description***********\n\nRead-only, reset value `0`. Fields: [`R`](gpio_in0::R)."]
pub type GPIO_IN0 = crate::Reg<gpio_in0::GPIO_IN0_SPEC>;
#[doc = "*******Description***********"]
pub mod gpio_in0;
#[doc = "*******Description***********\n\nRead-only, reset value `0`. Fields: [`R`](gpio_in1::R)."]
pub type GPIO_IN1 = crate::Reg<gpio_in1::GPIO_IN1_SPEC>;
#[doc = "*******Description***********"]
pub mod gpio_in1;
#[doc = "*******Description***********\n\nRead-only, reset value `0`. Fields: [`R`](slc0host_token_rdata::R)."]
pub type SLC0HOST_TOKEN_RDATA = crate::Reg<slc0host_token_rdata::SLC0HOST_TOKEN_RDATA_SPEC>;
#[doc = "*******Description***********"]
pub mod slc0host_token_rdata;
#[doc = "*******Description***********\n\nRead-only, reset value `0`. Fields: [`R`](slc0_host_pf::R)."]
pub type SLC0_HOST_PF = crate::Reg<slc0_host_pf::SLC0_HOST_PF_SPEC>;
#[doc = "*******Description***********"]
pub mod slc0_host_pf;
#[doc = "*******Description***********\n\nRead-only, reset value `0`. Fields: [`R`](slc1_host_pf::R)."]
pub type SLC1_HOST_PF = crate::Reg<slc1_host_pf::SLC1_HOST_PF_SPEC>;
#[doc = "*******Description***********"]
pub mod slc1_host_pf;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](slc0host_int_raw::R), [`W`](slc0host_int_raw::W)."]
pub type SLC0HOST_INT_RAW = crate::Reg<slc0host_int_raw::SLC0HOST_INT_RAW_SPEC>;
#[doc = "*******Description***********"]
pub mod slc0host_int_raw;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](slc1host_int_raw::R), [`W`](slc1host_int_raw::W)."]
pub type SLC1HOST_INT_RAW = crate::Reg<slc1host_int_raw::SLC1HOST_INT_RAW_SPEC>;
#[doc = "*******Description***********"]
pub mod slc1host_int_raw;
#[doc = "*******Description***********\n\nRead-only, reset value `0`. Fields: [`R`](slc0host_int_st::R)."]
pub type SLC0HOST_INT_ST = crate::Reg<slc0host_int_st::SLC0HOST_INT_ST_SPEC>;
#[doc = "*******Description***********"]
pub mod slc0host_int_st;
#[doc = "*******Description***********\n\nRead-only, reset value `0`. Fields: [`R`](slc1host_int_st::R)."]
pub type SLC1HOST_INT_ST = crate::Reg<slc1host_int_st::SLC1HOST_INT_ST_SPEC>;
#[doc = "*******Description***********"]
pub mod slc1host_int_st;
#[doc = "*******Description***********\n\nRead-only, reset value `0`. Fields: [`R`](pkt_len::R)."]
pub type PKT_LEN = crate::Reg<pkt_len::PKT_LEN_SPEC>;
#[doc = "*******Description***********"]
pub mod pkt_len;
#[doc = "*******Description***********\n\nRead-only, reset value `0`. Fields: [`R`](state_w0::R)."]
pub type STATE_W0 = crate::Reg<state_w0::STATE_W0_SPEC>;
#[doc = "*******Description***********"]
pub mod state_w0;
#[doc = "*******Description***********\n\nRead-only, reset value `0`. Fields: [`R`](state_w1::R)."]
pub type STATE_W1 = crate::Reg<state_w1::STATE_W1_SPEC>;
#[doc = "*******Description***********"]
pub mod state_w1;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](conf_w0::R), [`W`](conf_w0::W)."]
pub type CONF_W0 = crate::Reg<conf_w0::CONF_W0_SPEC>;
#[doc = "*******Description***********"]
pub mod conf_w0;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](conf_w1::R), [`W`](conf_w1::W)."]
pub type CONF_W1 = crate::Reg<conf_w1::CONF_W1_SPEC>;
#[doc = "*******Description***********"]
pub mod conf_w1;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](conf_w2::R), [`W`](conf_w2::W)."]
pub type CONF_W2 = crate::Reg<conf_w2::CONF_W2_SPEC>;
#[doc = "*******Description***********"]
pub mod conf_w2;
#[doc = "*******Description***********\n\nRead-write, reset value `0xc0`. Fields: [`R`](conf_w3::R), [`W`](conf_w3::W)."]
pub type CONF_W3 = crate::Reg<conf_w3::CONF_W3_SPEC>;
#[doc = "*******Description***********"]
pub mod conf_w3;
#[doc = "*******Description***********\n\nRead-write, reset value `0x01ff`. Fields: [`R`](conf_w4::R), [`W`](conf_w4::W)."]
pub type CONF_W4 = crate::Reg<conf_w4::CONF_W4_SPEC>;
#[doc = "*******Description***********"]
pub mod conf_w4;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](conf_w5::R), [`W`](conf_w5::W)."]
pub type CONF_W5 = crate::Reg<conf_w5::CONF_W5_SPEC>;
#[doc = "*******Description***********"]
pub mod conf_w5;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](win_cmd::R), [`W`](win_cmd::W)."]
pub type WIN_CMD = crate::Reg<win_cmd::WIN_CMD_SPEC>;
#[doc = "*******Description***********"]
pub mod win_cmd;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](conf_w6::R), [`W`](conf_w6::W)."]
pub type CONF_W6 = crate::Reg<conf_w6::CONF_W6_SPEC>;
#[doc = "*******Description***********"]
pub mod conf_w6;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](conf_w7::R), [`W`](conf_w7::W)."]
pub type CONF_W7 = crate::Reg<conf_w7::CONF_W7_SPEC>;
#[doc = "*******Description***********"]
pub mod conf_w7;
#[doc = "*******Description***********\n\nRead-only, reset value `0`. Fields: [`R`](pkt_len0::R)."]
pub type PKT_LEN0 = crate::Reg<pkt_len0::PKT_LEN0_SPEC>;
#[doc = "*******Description***********"]
pub mod pkt_len0;
#[doc = "*******Description***********\n\nRead-only, reset value `0`. Fields: [`R`](pkt_len1::R)."]
pub type PKT_LEN1 = crate::Reg<pkt_len1::PKT_LEN1_SPEC>;
#[doc = "*******Description***********"]
pub mod pkt_len1;
#[doc = "*******Description***********\n\nRead-only, reset value `0`. Fields: [`R`](pkt_len2::R)."]
pub type PKT_LEN2 = crate::Reg<pkt_len2::PKT_LEN2_SPEC>;
#[doc = "*******Description***********"]
pub mod pkt_len2;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](conf_w8::R), [`W`](conf_w8::W)."]
pub type CONF_W8 = crate::Reg<conf_w8::CONF_W8_SPEC>;
#[doc = "*******Description***********"]
pub mod conf_w8;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](conf_w9::R), [`W`](conf_w9::W)."]
pub type CONF_W9 = crate::Reg<conf_w9::CONF_W9_SPEC>;
#[doc = "*******Description***********"]
pub mod conf_w9;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](conf_w10::R), [`W`](conf_w10::W)."]
pub type CONF_W10 = crate::Reg<conf_w10::CONF_W10_SPEC>;
#[doc = "*******Description***********"]
pub mod conf_w10;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](conf_w11::R), [`W`](conf_w11::W)."]
pub type CONF_W11 = crate::Reg<conf_w11::CONF_W11_SPEC>;
#[doc = "*******Description***********"]
pub mod conf_w11;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](conf_w12::R), [`W`](conf_w12::W)."]
pub type CONF_W12 = crate::Reg<conf_w12::CONF_W12_SPEC>;
#[doc = "*******Description***********"]
pub mod conf_w12;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](conf_w13::R), [`W`](conf_w13::W)."]
pub type CONF_W13 = crate::Reg<conf_w13::CONF_W13_SPEC>;
#[doc = "*******Description***********"]
pub mod conf_w13;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](conf_w14::R), [`W`](conf_w14::W)."]
pub type CONF_W14 = crate::Reg<conf_w14::CONF_W14_SPEC>;
#[doc = "*******Description***********"]
pub mod conf_w14;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](conf_w15::R), [`W`](conf_w15::W)."]
pub type CONF_W15 = crate::Reg<conf_w15::CONF_W15_SPEC>;
#[doc = "*******Description***********"]
pub mod conf_w15;
#[doc = "*******Description***********\n\nRead-only, reset value `0`. Fields: [`R`](check_sum0::R)."]
pub type CHECK_SUM0 = crate::Reg<check_sum0::CHECK_SUM0_SPEC>;
#[doc = "*******Description***********"]
pub mod check_sum0;
#[doc = "*******Description***********\n\nRead-only, reset value `0x013f`. Fields: [`R`](check_sum1::R)."]
pub type CHECK_SUM1 = crate::Reg<check_sum1::CHECK_SUM1_SPEC>;
#[doc = "*******Description***********"]
pub mod check_sum1;
#[doc = "*******Description***********\n\nRead-only, reset value `0`. Fields: [`R`](slc1host_token_rdata::R)."]
pub type SLC1HOST_TOKEN_RDATA = crate::Reg<slc1host_token_rdata::SLC1HOST_TOKEN_RDATA_SPEC>;
#[doc = "*******Description***********"]
pub mod slc1host_token_rdata;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](slc0host_token_wdata::R), [`W`](slc0host_token_wdata::W)."]
pub type SLC0HOST_TOKEN_WDATA = crate::Reg<slc0host_token_wdata::SLC0HOST_TOKEN_WDATA_SPEC>;
#[doc = "*******Description***********"]
pub mod slc0host_token_wdata;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](slc1host_token_wdata::R), [`W`](slc1host_token_wdata::W)."]
pub type SLC1HOST_TOKEN_WDATA = crate::Reg<slc1host_token_wdata::SLC1HOST_TOKEN_WDATA_SPEC>;
#[doc = "*******Description***********"]
pub mod slc1host_token_wdata;
#[doc = "*******Description***********\n\nWrite-only, reset value `0`. Fields: [`W`](token_con::W)."]
pub type TOKEN_CON = crate::Reg<token_con::TOKEN_CON_SPEC>;
#[doc = "*******Description***********"]
pub mod token_con;
#[doc = "*******Description***********\n\nWrite-only, reset value `0`. Fields: [`W`](slc0host_int_clr::W)."]
pub type SLC0HOST_INT_CLR = crate::Reg<slc0host_int_clr::SLC0HOST_INT_CLR_SPEC>;
#[doc = "*******Description***********"]
pub mod slc0host_int_clr;
#[doc = "*******Description***********\n\nWrite-only, reset value `0`. Fields: [`W`](slc1host_int_clr::W)."]
pub type SLC1HOST_INT_CLR = crate::Reg<slc1host_int_clr::SLC1HOST_INT_CLR_SPEC>;
#[doc = "*******Description***********"]
pub mod slc1host_int_clr;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](slc0host_func1_int_ena::R), [`W`](slc0host_func1_int_ena::W)."]
pub type SLC0HOST_FUNC1_INT_ENA = crate::Reg<slc0host_func1_int_ena::SLC0HOST_FUNC1_INT_ENA_SPEC>;
#[doc = "*******Description***********"]
pub mod slc0host_func1_int_ena;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](slc1host_func1_int_ena::R), [`W`](slc1host_func1_int_ena::W)."]
pub type SLC1HOST_FUNC1_INT_ENA = crate::Reg<slc1host_func1_int_ena::SLC1HOST_FUNC1_INT_ENA_SPEC>;
#[doc = "*******Description***********"]
pub mod slc1host_func1_int_ena;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](slc0host_func2_int_ena::R), [`W`](slc0host_func2_int_ena::W)."]
pub type SLC0HOST_FUNC2_INT_ENA = crate::Reg<slc0host_func2_int_ena::SLC0HOST_FUNC2_INT_ENA_SPEC>;
#[doc = "*******Description***********"]
pub mod slc0host_func2_int_ena;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](slc1host_func2_int_ena::R), [`W`](slc1host_func2_int_ena::W)."]
pub type SLC1HOST_FUNC2_INT_ENA = crate::Reg<slc1host_func2_int_ena::SLC1HOST_FUNC2_INT_ENA_SPEC>;
#[doc = "*******Description***********"]
pub mod slc1host_func2_int_ena;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](slc0host_int_ena::R), [`W`](slc0host_int_ena::W)."]
pub type SLC0HOST_INT_ENA = crate::Reg<slc0host_int_ena::SLC0HOST_INT_ENA_SPEC>;
#[doc = "*******Description***********"]
pub mod slc0host_int_ena;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](slc1host_int_ena::R), [`W`](slc1host_int_ena::W)."]
pub type SLC1HOST_INT_ENA = crate::Reg<slc1host_int_ena::SLC1HOST_INT_ENA_SPEC>;
#[doc = "*******Description***********"]
pub mod slc1host_int_ena;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](slc0host_rx_infor::R), [`W`](slc0host_rx_infor::W)."]
pub type SLC0HOST_RX_INFOR = crate::Reg<slc0host_rx_infor::SLC0HOST_RX_INFOR_SPEC>;
#[doc = "*******Description***********"]
pub mod slc0host_rx_infor;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](slc1host_rx_infor::R), [`W`](slc1host_rx_infor::W)."]
pub type SLC1HOST_RX_INFOR = crate::Reg<slc1host_rx_infor::SLC1HOST_RX_INFOR_SPEC>;
#[doc = "*******Description***********"]
pub mod slc1host_rx_infor;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](slc0host_len_wd::R), [`W`](slc0host_len_wd::W)."]
pub type SLC0HOST_LEN_WD = crate::Reg<slc0host_len_wd::SLC0HOST_LEN_WD_SPEC>;
#[doc = "*******Description***********"]
pub mod slc0host_len_wd;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](slc_apbwin_wdata::R), [`W`](slc_apbwin_wdata::W)."]
pub type SLC_APBWIN_WDATA = crate::Reg<slc_apbwin_wdata::SLC_APBWIN_WDATA_SPEC>;
#[doc = "*******Description***********"]
pub mod slc_apbwin_wdata;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](slc_apbwin_conf::R), [`W`](slc_apbwin_conf::W)."]
pub type SLC_APBWIN_CONF = crate::Reg<slc_apbwin_conf::SLC_APBWIN_CONF_SPEC>;
#[doc = "*******Description***********"]
pub mod slc_apbwin_conf;
#[doc = "*******Description***********\n\nRead-only, reset value `0`. Fields: [`R`](slc_apbwin_rdata::R)."]
pub type SLC_APBWIN_RDATA = crate::Reg<slc_apbwin_rdata::SLC_APBWIN_RDATA_SPEC>;
#[doc = "*******Description***********"]
pub mod slc_apbwin_rdata;
#[doc = "*******Description***********\n\nRead-write, reset value `0x0003_c044`. Fields: [`R`](rdclr0::R), [`W`](rdclr0::W)."]
pub type RDCLR0 = crate::Reg<rdclr0::RDCLR0_SPEC>;
#[doc = "*******Description***********"]
pub mod rdclr0;
#[doc = "*******Description***********\n\nRead-write, reset value `0x0003_c1e0`. Fields: [`R`](rdclr1::R), [`W`](rdclr1::W)."]
pub type RDCLR1 = crate::Reg<rdclr1::RDCLR1_SPEC>;
#[doc = "*******Description***********"]
pub mod rdclr1;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](slc0host_int_ena1::R), [`W`](slc0host_int_ena1::W)."]
pub type SLC0HOST_INT_ENA1 = crate::Reg<slc0host_int_ena1::SLC0HOST_INT_ENA1_SPEC>;
#[doc = "*******Description***********"]
pub mod slc0host_int_ena1;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](slc1host_int_ena1::R), [`W`](slc1host_int_ena1::W)."]
pub type SLC1HOST_INT_ENA1 = crate::Reg<slc1host_int_ena1::SLC1HOST_INT_ENA1_SPEC>;
#[doc = "*******Description***********"]
pub mod slc1host_int_ena1;
#[doc = "*******Description***********\n\nRead-write, reset value `0x2106_0700`. Fields: [`R`](slchostdate::R), [`W`](slchostdate::W)."]
pub type SLCHOSTDATE = crate::Reg<slchostdate::SLCHOSTDATE_SPEC>;
#[doc = "*******Description***********"]
pub mod slchostdate;
#[doc = "*******Description***********\n\nRead-write, reset value `0x0600`. Fields: [`R`](slchostid::R), [`W`](slchostid::W)."]
pub type SLCHOSTID = crate::Reg<slchostid::SLCHOSTID_SPEC>;
#[doc = "*******Description***********"]
pub mod slchostid;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = "*******Description***********"]
pub mod conf;
#[doc = "*******Description***********\n\nRead-write, reset value `0`. Fields: [`R`](inf_st::R), [`W`](inf_st::W)."]
pub type INF_ST = crate::Reg<inf_st::INF_ST_SPEC>;
#[doc = "*******Description***********"]
pub mod inf_st;
