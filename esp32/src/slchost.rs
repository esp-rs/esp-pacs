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
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn host_slchost_func2_0(self) -> HOST_SLCHOST_FUNC2_0 {
        unsafe { <HOST_SLCHOST_FUNC2_0>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn host_slchost_func2_1(self) -> HOST_SLCHOST_FUNC2_1 {
        unsafe { <HOST_SLCHOST_FUNC2_1>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn host_slchost_func2_2(self) -> HOST_SLCHOST_FUNC2_2 {
        unsafe { <HOST_SLCHOST_FUNC2_2>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x34 - "]
    #[inline(always)]
    pub const fn host_slchost_gpio_status0(self) -> HOST_SLCHOST_GPIO_STATUS0 {
        unsafe { <HOST_SLCHOST_GPIO_STATUS0>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - "]
    #[inline(always)]
    pub const fn host_slchost_gpio_status1(self) -> HOST_SLCHOST_GPIO_STATUS1 {
        unsafe { <HOST_SLCHOST_GPIO_STATUS1>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - "]
    #[inline(always)]
    pub const fn host_slchost_gpio_in0(self) -> HOST_SLCHOST_GPIO_IN0 {
        unsafe { <HOST_SLCHOST_GPIO_IN0>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - "]
    #[inline(always)]
    pub const fn host_slchost_gpio_in1(self) -> HOST_SLCHOST_GPIO_IN1 {
        unsafe { <HOST_SLCHOST_GPIO_IN1>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - "]
    #[inline(always)]
    pub const fn host_slc0host_token_rdata(self) -> HOST_SLC0HOST_TOKEN_RDATA {
        unsafe { <HOST_SLC0HOST_TOKEN_RDATA>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - "]
    #[inline(always)]
    pub const fn host_slc0_host_pf(self) -> HOST_SLC0_HOST_PF {
        unsafe { <HOST_SLC0_HOST_PF>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - "]
    #[inline(always)]
    pub const fn host_slc1_host_pf(self) -> HOST_SLC1_HOST_PF {
        unsafe { <HOST_SLC1_HOST_PF>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - "]
    #[inline(always)]
    pub const fn host_slc0host_int_raw(self) -> HOST_SLC0HOST_INT_RAW {
        unsafe { <HOST_SLC0HOST_INT_RAW>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - "]
    #[inline(always)]
    pub const fn host_slc1host_int_raw(self) -> HOST_SLC1HOST_INT_RAW {
        unsafe { <HOST_SLC1HOST_INT_RAW>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - "]
    #[inline(always)]
    pub const fn host_slc0host_int_st(self) -> HOST_SLC0HOST_INT_ST {
        unsafe { <HOST_SLC0HOST_INT_ST>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - "]
    #[inline(always)]
    pub const fn host_slc1host_int_st(self) -> HOST_SLC1HOST_INT_ST {
        unsafe { <HOST_SLC1HOST_INT_ST>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - "]
    #[inline(always)]
    pub const fn host_slchost_pkt_len(self) -> HOST_SLCHOST_PKT_LEN {
        unsafe { <HOST_SLCHOST_PKT_LEN>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - "]
    #[inline(always)]
    pub const fn host_slchost_state_w0(self) -> HOST_SLCHOST_STATE_W0 {
        unsafe { <HOST_SLCHOST_STATE_W0>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - "]
    #[inline(always)]
    pub const fn host_slchost_state_w1(self) -> HOST_SLCHOST_STATE_W1 {
        unsafe { <HOST_SLCHOST_STATE_W1>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - "]
    #[inline(always)]
    pub const fn host_slchost_conf_w0(self) -> HOST_SLCHOST_CONF_W0 {
        unsafe { <HOST_SLCHOST_CONF_W0>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - "]
    #[inline(always)]
    pub const fn host_slchost_conf_w1(self) -> HOST_SLCHOST_CONF_W1 {
        unsafe { <HOST_SLCHOST_CONF_W1>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - "]
    #[inline(always)]
    pub const fn host_slchost_conf_w2(self) -> HOST_SLCHOST_CONF_W2 {
        unsafe { <HOST_SLCHOST_CONF_W2>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - "]
    #[inline(always)]
    pub const fn host_slchost_conf_w3(self) -> HOST_SLCHOST_CONF_W3 {
        unsafe { <HOST_SLCHOST_CONF_W3>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - "]
    #[inline(always)]
    pub const fn host_slchost_conf_w4(self) -> HOST_SLCHOST_CONF_W4 {
        unsafe { <HOST_SLCHOST_CONF_W4>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - "]
    #[inline(always)]
    pub const fn host_slchost_conf_w5(self) -> HOST_SLCHOST_CONF_W5 {
        unsafe { <HOST_SLCHOST_CONF_W5>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - "]
    #[inline(always)]
    pub const fn host_slchost_win_cmd(self) -> HOST_SLCHOST_WIN_CMD {
        unsafe { <HOST_SLCHOST_WIN_CMD>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - "]
    #[inline(always)]
    pub const fn host_slchost_conf_w6(self) -> HOST_SLCHOST_CONF_W6 {
        unsafe { <HOST_SLCHOST_CONF_W6>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - "]
    #[inline(always)]
    pub const fn host_slchost_conf_w7(self) -> HOST_SLCHOST_CONF_W7 {
        unsafe { <HOST_SLCHOST_CONF_W7>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - "]
    #[inline(always)]
    pub const fn host_slchost_pkt_len0(self) -> HOST_SLCHOST_PKT_LEN0 {
        unsafe { <HOST_SLCHOST_PKT_LEN0>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - "]
    #[inline(always)]
    pub const fn host_slchost_pkt_len1(self) -> HOST_SLCHOST_PKT_LEN1 {
        unsafe { <HOST_SLCHOST_PKT_LEN1>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - "]
    #[inline(always)]
    pub const fn host_slchost_pkt_len2(self) -> HOST_SLCHOST_PKT_LEN2 {
        unsafe { <HOST_SLCHOST_PKT_LEN2>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - "]
    #[inline(always)]
    pub const fn host_slchost_conf_w8(self) -> HOST_SLCHOST_CONF_W8 {
        unsafe { <HOST_SLCHOST_CONF_W8>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - "]
    #[inline(always)]
    pub const fn host_slchost_conf_w9(self) -> HOST_SLCHOST_CONF_W9 {
        unsafe { <HOST_SLCHOST_CONF_W9>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - "]
    #[inline(always)]
    pub const fn host_slchost_conf_w10(self) -> HOST_SLCHOST_CONF_W10 {
        unsafe { <HOST_SLCHOST_CONF_W10>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - "]
    #[inline(always)]
    pub const fn host_slchost_conf_w11(self) -> HOST_SLCHOST_CONF_W11 {
        unsafe { <HOST_SLCHOST_CONF_W11>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - "]
    #[inline(always)]
    pub const fn host_slchost_conf_w12(self) -> HOST_SLCHOST_CONF_W12 {
        unsafe { <HOST_SLCHOST_CONF_W12>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - "]
    #[inline(always)]
    pub const fn host_slchost_conf_w13(self) -> HOST_SLCHOST_CONF_W13 {
        unsafe { <HOST_SLCHOST_CONF_W13>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - "]
    #[inline(always)]
    pub const fn host_slchost_conf_w14(self) -> HOST_SLCHOST_CONF_W14 {
        unsafe { <HOST_SLCHOST_CONF_W14>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - "]
    #[inline(always)]
    pub const fn host_slchost_conf_w15(self) -> HOST_SLCHOST_CONF_W15 {
        unsafe { <HOST_SLCHOST_CONF_W15>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - "]
    #[inline(always)]
    pub const fn host_slchost_check_sum0(self) -> HOST_SLCHOST_CHECK_SUM0 {
        unsafe { <HOST_SLCHOST_CHECK_SUM0>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - "]
    #[inline(always)]
    pub const fn host_slchost_check_sum1(self) -> HOST_SLCHOST_CHECK_SUM1 {
        unsafe { <HOST_SLCHOST_CHECK_SUM1>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - "]
    #[inline(always)]
    pub const fn host_slc1host_token_rdata(self) -> HOST_SLC1HOST_TOKEN_RDATA {
        unsafe { <HOST_SLC1HOST_TOKEN_RDATA>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - "]
    #[inline(always)]
    pub const fn host_slc0host_token_wdata(self) -> HOST_SLC0HOST_TOKEN_WDATA {
        unsafe { <HOST_SLC0HOST_TOKEN_WDATA>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - "]
    #[inline(always)]
    pub const fn host_slc1host_token_wdata(self) -> HOST_SLC1HOST_TOKEN_WDATA {
        unsafe { <HOST_SLC1HOST_TOKEN_WDATA>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - "]
    #[inline(always)]
    pub const fn host_slchost_token_con(self) -> HOST_SLCHOST_TOKEN_CON {
        unsafe { <HOST_SLCHOST_TOKEN_CON>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - "]
    #[inline(always)]
    pub const fn host_slc0host_int_clr(self) -> HOST_SLC0HOST_INT_CLR {
        unsafe { <HOST_SLC0HOST_INT_CLR>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - "]
    #[inline(always)]
    pub const fn host_slc1host_int_clr(self) -> HOST_SLC1HOST_INT_CLR {
        unsafe { <HOST_SLC1HOST_INT_CLR>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - "]
    #[inline(always)]
    pub const fn host_slc0host_func1_int_ena(self) -> HOST_SLC0HOST_FUNC1_INT_ENA {
        unsafe { <HOST_SLC0HOST_FUNC1_INT_ENA>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - "]
    #[inline(always)]
    pub const fn host_slc1host_func1_int_ena(self) -> HOST_SLC1HOST_FUNC1_INT_ENA {
        unsafe { <HOST_SLC1HOST_FUNC1_INT_ENA>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - "]
    #[inline(always)]
    pub const fn host_slc0host_func2_int_ena(self) -> HOST_SLC0HOST_FUNC2_INT_ENA {
        unsafe { <HOST_SLC0HOST_FUNC2_INT_ENA>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - "]
    #[inline(always)]
    pub const fn host_slc1host_func2_int_ena(self) -> HOST_SLC1HOST_FUNC2_INT_ENA {
        unsafe { <HOST_SLC1HOST_FUNC2_INT_ENA>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - "]
    #[inline(always)]
    pub const fn host_slc0host_int_ena(self) -> HOST_SLC0HOST_INT_ENA {
        unsafe { <HOST_SLC0HOST_INT_ENA>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - "]
    #[inline(always)]
    pub const fn host_slc1host_int_ena(self) -> HOST_SLC1HOST_INT_ENA {
        unsafe { <HOST_SLC1HOST_INT_ENA>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - "]
    #[inline(always)]
    pub const fn host_slc0host_rx_infor(self) -> HOST_SLC0HOST_RX_INFOR {
        unsafe { <HOST_SLC0HOST_RX_INFOR>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - "]
    #[inline(always)]
    pub const fn host_slc1host_rx_infor(self) -> HOST_SLC1HOST_RX_INFOR {
        unsafe { <HOST_SLC1HOST_RX_INFOR>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - "]
    #[inline(always)]
    pub const fn host_slc0host_len_wd(self) -> HOST_SLC0HOST_LEN_WD {
        unsafe { <HOST_SLC0HOST_LEN_WD>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - "]
    #[inline(always)]
    pub const fn host_slc_apbwin_wdata(self) -> HOST_SLC_APBWIN_WDATA {
        unsafe { <HOST_SLC_APBWIN_WDATA>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - "]
    #[inline(always)]
    pub const fn host_slc_apbwin_conf(self) -> HOST_SLC_APBWIN_CONF {
        unsafe { <HOST_SLC_APBWIN_CONF>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - "]
    #[inline(always)]
    pub const fn host_slc_apbwin_rdata(self) -> HOST_SLC_APBWIN_RDATA {
        unsafe { <HOST_SLC_APBWIN_RDATA>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - "]
    #[inline(always)]
    pub const fn host_slchost_rdclr0(self) -> HOST_SLCHOST_RDCLR0 {
        unsafe { <HOST_SLCHOST_RDCLR0>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - "]
    #[inline(always)]
    pub const fn host_slchost_rdclr1(self) -> HOST_SLCHOST_RDCLR1 {
        unsafe { <HOST_SLCHOST_RDCLR1>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - "]
    #[inline(always)]
    pub const fn host_slc0host_int_ena1(self) -> HOST_SLC0HOST_INT_ENA1 {
        unsafe { <HOST_SLC0HOST_INT_ENA1>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - "]
    #[inline(always)]
    pub const fn host_slc1host_int_ena1(self) -> HOST_SLC1HOST_INT_ENA1 {
        unsafe { <HOST_SLC1HOST_INT_ENA1>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x178 - "]
    #[inline(always)]
    pub const fn host_slchostdate(self) -> HOST_SLCHOSTDATE {
        unsafe { <HOST_SLCHOSTDATE>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - "]
    #[inline(always)]
    pub const fn host_slchostid(self) -> HOST_SLCHOSTID {
        unsafe { <HOST_SLCHOSTID>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x1f0 - "]
    #[inline(always)]
    pub const fn host_slchost_conf(self) -> HOST_SLCHOST_CONF {
        unsafe { <HOST_SLCHOST_CONF>::from_ptr(self.ptr.wrapping_add(496).cast()) }
    }
    #[doc = "0x1f4 - "]
    #[inline(always)]
    pub const fn host_slchost_inf_st(self) -> HOST_SLCHOST_INF_ST {
        unsafe { <HOST_SLCHOST_INF_ST>::from_ptr(self.ptr.wrapping_add(500).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slchost_func2_0::R), [`W`](host_slchost_func2_0::W)."]
pub type HOST_SLCHOST_FUNC2_0 = crate::Reg<host_slchost_func2_0::HOST_SLCHOST_FUNC2_0_SPEC>;
#[doc = ""]
pub mod host_slchost_func2_0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slchost_func2_1::R), [`W`](host_slchost_func2_1::W)."]
pub type HOST_SLCHOST_FUNC2_1 = crate::Reg<host_slchost_func2_1::HOST_SLCHOST_FUNC2_1_SPEC>;
#[doc = ""]
pub mod host_slchost_func2_1;
#[doc = "Read-write, reset value `0x01`. Fields: [`R`](host_slchost_func2_2::R), [`W`](host_slchost_func2_2::W)."]
pub type HOST_SLCHOST_FUNC2_2 = crate::Reg<host_slchost_func2_2::HOST_SLCHOST_FUNC2_2_SPEC>;
#[doc = ""]
pub mod host_slchost_func2_2;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slchost_gpio_status0::R)."]
pub type HOST_SLCHOST_GPIO_STATUS0 =
    crate::Reg<host_slchost_gpio_status0::HOST_SLCHOST_GPIO_STATUS0_SPEC>;
#[doc = ""]
pub mod host_slchost_gpio_status0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slchost_gpio_status1::R)."]
pub type HOST_SLCHOST_GPIO_STATUS1 =
    crate::Reg<host_slchost_gpio_status1::HOST_SLCHOST_GPIO_STATUS1_SPEC>;
#[doc = ""]
pub mod host_slchost_gpio_status1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slchost_gpio_in0::R)."]
pub type HOST_SLCHOST_GPIO_IN0 = crate::Reg<host_slchost_gpio_in0::HOST_SLCHOST_GPIO_IN0_SPEC>;
#[doc = ""]
pub mod host_slchost_gpio_in0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slchost_gpio_in1::R)."]
pub type HOST_SLCHOST_GPIO_IN1 = crate::Reg<host_slchost_gpio_in1::HOST_SLCHOST_GPIO_IN1_SPEC>;
#[doc = ""]
pub mod host_slchost_gpio_in1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slc0host_token_rdata::R)."]
pub type HOST_SLC0HOST_TOKEN_RDATA =
    crate::Reg<host_slc0host_token_rdata::HOST_SLC0HOST_TOKEN_RDATA_SPEC>;
#[doc = ""]
pub mod host_slc0host_token_rdata;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slc0_host_pf::R)."]
pub type HOST_SLC0_HOST_PF = crate::Reg<host_slc0_host_pf::HOST_SLC0_HOST_PF_SPEC>;
#[doc = ""]
pub mod host_slc0_host_pf;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slc1_host_pf::R)."]
pub type HOST_SLC1_HOST_PF = crate::Reg<host_slc1_host_pf::HOST_SLC1_HOST_PF_SPEC>;
#[doc = ""]
pub mod host_slc1_host_pf;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slc0host_int_raw::R)."]
pub type HOST_SLC0HOST_INT_RAW = crate::Reg<host_slc0host_int_raw::HOST_SLC0HOST_INT_RAW_SPEC>;
#[doc = ""]
pub mod host_slc0host_int_raw;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slc1host_int_raw::R)."]
pub type HOST_SLC1HOST_INT_RAW = crate::Reg<host_slc1host_int_raw::HOST_SLC1HOST_INT_RAW_SPEC>;
#[doc = ""]
pub mod host_slc1host_int_raw;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slc0host_int_st::R)."]
pub type HOST_SLC0HOST_INT_ST = crate::Reg<host_slc0host_int_st::HOST_SLC0HOST_INT_ST_SPEC>;
#[doc = ""]
pub mod host_slc0host_int_st;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slc1host_int_st::R)."]
pub type HOST_SLC1HOST_INT_ST = crate::Reg<host_slc1host_int_st::HOST_SLC1HOST_INT_ST_SPEC>;
#[doc = ""]
pub mod host_slc1host_int_st;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slchost_pkt_len::R)."]
pub type HOST_SLCHOST_PKT_LEN = crate::Reg<host_slchost_pkt_len::HOST_SLCHOST_PKT_LEN_SPEC>;
#[doc = ""]
pub mod host_slchost_pkt_len;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slchost_state_w0::R)."]
pub type HOST_SLCHOST_STATE_W0 = crate::Reg<host_slchost_state_w0::HOST_SLCHOST_STATE_W0_SPEC>;
#[doc = ""]
pub mod host_slchost_state_w0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slchost_state_w1::R)."]
pub type HOST_SLCHOST_STATE_W1 = crate::Reg<host_slchost_state_w1::HOST_SLCHOST_STATE_W1_SPEC>;
#[doc = ""]
pub mod host_slchost_state_w1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slchost_conf_w0::R), [`W`](host_slchost_conf_w0::W)."]
pub type HOST_SLCHOST_CONF_W0 = crate::Reg<host_slchost_conf_w0::HOST_SLCHOST_CONF_W0_SPEC>;
#[doc = ""]
pub mod host_slchost_conf_w0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slchost_conf_w1::R), [`W`](host_slchost_conf_w1::W)."]
pub type HOST_SLCHOST_CONF_W1 = crate::Reg<host_slchost_conf_w1::HOST_SLCHOST_CONF_W1_SPEC>;
#[doc = ""]
pub mod host_slchost_conf_w1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slchost_conf_w2::R), [`W`](host_slchost_conf_w2::W)."]
pub type HOST_SLCHOST_CONF_W2 = crate::Reg<host_slchost_conf_w2::HOST_SLCHOST_CONF_W2_SPEC>;
#[doc = ""]
pub mod host_slchost_conf_w2;
#[doc = "Read-write, reset value `0xc0`. Fields: [`R`](host_slchost_conf_w3::R), [`W`](host_slchost_conf_w3::W)."]
pub type HOST_SLCHOST_CONF_W3 = crate::Reg<host_slchost_conf_w3::HOST_SLCHOST_CONF_W3_SPEC>;
#[doc = ""]
pub mod host_slchost_conf_w3;
#[doc = "Read-write, reset value `0x01ff`. Fields: [`R`](host_slchost_conf_w4::R), [`W`](host_slchost_conf_w4::W)."]
pub type HOST_SLCHOST_CONF_W4 = crate::Reg<host_slchost_conf_w4::HOST_SLCHOST_CONF_W4_SPEC>;
#[doc = ""]
pub mod host_slchost_conf_w4;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slchost_conf_w5::R), [`W`](host_slchost_conf_w5::W)."]
pub type HOST_SLCHOST_CONF_W5 = crate::Reg<host_slchost_conf_w5::HOST_SLCHOST_CONF_W5_SPEC>;
#[doc = ""]
pub mod host_slchost_conf_w5;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slchost_win_cmd::R), [`W`](host_slchost_win_cmd::W)."]
pub type HOST_SLCHOST_WIN_CMD = crate::Reg<host_slchost_win_cmd::HOST_SLCHOST_WIN_CMD_SPEC>;
#[doc = ""]
pub mod host_slchost_win_cmd;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slchost_conf_w6::R), [`W`](host_slchost_conf_w6::W)."]
pub type HOST_SLCHOST_CONF_W6 = crate::Reg<host_slchost_conf_w6::HOST_SLCHOST_CONF_W6_SPEC>;
#[doc = ""]
pub mod host_slchost_conf_w6;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slchost_conf_w7::R), [`W`](host_slchost_conf_w7::W)."]
pub type HOST_SLCHOST_CONF_W7 = crate::Reg<host_slchost_conf_w7::HOST_SLCHOST_CONF_W7_SPEC>;
#[doc = ""]
pub mod host_slchost_conf_w7;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slchost_pkt_len0::R)."]
pub type HOST_SLCHOST_PKT_LEN0 = crate::Reg<host_slchost_pkt_len0::HOST_SLCHOST_PKT_LEN0_SPEC>;
#[doc = ""]
pub mod host_slchost_pkt_len0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slchost_pkt_len1::R)."]
pub type HOST_SLCHOST_PKT_LEN1 = crate::Reg<host_slchost_pkt_len1::HOST_SLCHOST_PKT_LEN1_SPEC>;
#[doc = ""]
pub mod host_slchost_pkt_len1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slchost_pkt_len2::R)."]
pub type HOST_SLCHOST_PKT_LEN2 = crate::Reg<host_slchost_pkt_len2::HOST_SLCHOST_PKT_LEN2_SPEC>;
#[doc = ""]
pub mod host_slchost_pkt_len2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slchost_conf_w8::R), [`W`](host_slchost_conf_w8::W)."]
pub type HOST_SLCHOST_CONF_W8 = crate::Reg<host_slchost_conf_w8::HOST_SLCHOST_CONF_W8_SPEC>;
#[doc = ""]
pub mod host_slchost_conf_w8;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slchost_conf_w9::R), [`W`](host_slchost_conf_w9::W)."]
pub type HOST_SLCHOST_CONF_W9 = crate::Reg<host_slchost_conf_w9::HOST_SLCHOST_CONF_W9_SPEC>;
#[doc = ""]
pub mod host_slchost_conf_w9;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slchost_conf_w10::R), [`W`](host_slchost_conf_w10::W)."]
pub type HOST_SLCHOST_CONF_W10 = crate::Reg<host_slchost_conf_w10::HOST_SLCHOST_CONF_W10_SPEC>;
#[doc = ""]
pub mod host_slchost_conf_w10;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slchost_conf_w11::R), [`W`](host_slchost_conf_w11::W)."]
pub type HOST_SLCHOST_CONF_W11 = crate::Reg<host_slchost_conf_w11::HOST_SLCHOST_CONF_W11_SPEC>;
#[doc = ""]
pub mod host_slchost_conf_w11;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slchost_conf_w12::R), [`W`](host_slchost_conf_w12::W)."]
pub type HOST_SLCHOST_CONF_W12 = crate::Reg<host_slchost_conf_w12::HOST_SLCHOST_CONF_W12_SPEC>;
#[doc = ""]
pub mod host_slchost_conf_w12;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slchost_conf_w13::R), [`W`](host_slchost_conf_w13::W)."]
pub type HOST_SLCHOST_CONF_W13 = crate::Reg<host_slchost_conf_w13::HOST_SLCHOST_CONF_W13_SPEC>;
#[doc = ""]
pub mod host_slchost_conf_w13;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slchost_conf_w14::R), [`W`](host_slchost_conf_w14::W)."]
pub type HOST_SLCHOST_CONF_W14 = crate::Reg<host_slchost_conf_w14::HOST_SLCHOST_CONF_W14_SPEC>;
#[doc = ""]
pub mod host_slchost_conf_w14;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slchost_conf_w15::R), [`W`](host_slchost_conf_w15::W)."]
pub type HOST_SLCHOST_CONF_W15 = crate::Reg<host_slchost_conf_w15::HOST_SLCHOST_CONF_W15_SPEC>;
#[doc = ""]
pub mod host_slchost_conf_w15;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slchost_check_sum0::R)."]
pub type HOST_SLCHOST_CHECK_SUM0 =
    crate::Reg<host_slchost_check_sum0::HOST_SLCHOST_CHECK_SUM0_SPEC>;
#[doc = ""]
pub mod host_slchost_check_sum0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slchost_check_sum1::R)."]
pub type HOST_SLCHOST_CHECK_SUM1 =
    crate::Reg<host_slchost_check_sum1::HOST_SLCHOST_CHECK_SUM1_SPEC>;
#[doc = ""]
pub mod host_slchost_check_sum1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slc1host_token_rdata::R)."]
pub type HOST_SLC1HOST_TOKEN_RDATA =
    crate::Reg<host_slc1host_token_rdata::HOST_SLC1HOST_TOKEN_RDATA_SPEC>;
#[doc = ""]
pub mod host_slc1host_token_rdata;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slc0host_token_wdata::R), [`W`](host_slc0host_token_wdata::W)."]
pub type HOST_SLC0HOST_TOKEN_WDATA =
    crate::Reg<host_slc0host_token_wdata::HOST_SLC0HOST_TOKEN_WDATA_SPEC>;
#[doc = ""]
pub mod host_slc0host_token_wdata;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slc1host_token_wdata::R), [`W`](host_slc1host_token_wdata::W)."]
pub type HOST_SLC1HOST_TOKEN_WDATA =
    crate::Reg<host_slc1host_token_wdata::HOST_SLC1HOST_TOKEN_WDATA_SPEC>;
#[doc = ""]
pub mod host_slc1host_token_wdata;
#[doc = "Write-only, reset value `0`. Fields: [`W`](host_slchost_token_con::W)."]
pub type HOST_SLCHOST_TOKEN_CON = crate::Reg<host_slchost_token_con::HOST_SLCHOST_TOKEN_CON_SPEC>;
#[doc = ""]
pub mod host_slchost_token_con;
#[doc = "Write-only, reset value `0`. Fields: [`W`](host_slc0host_int_clr::W)."]
pub type HOST_SLC0HOST_INT_CLR = crate::Reg<host_slc0host_int_clr::HOST_SLC0HOST_INT_CLR_SPEC>;
#[doc = ""]
pub mod host_slc0host_int_clr;
#[doc = "Write-only, reset value `0`. Fields: [`W`](host_slc1host_int_clr::W)."]
pub type HOST_SLC1HOST_INT_CLR = crate::Reg<host_slc1host_int_clr::HOST_SLC1HOST_INT_CLR_SPEC>;
#[doc = ""]
pub mod host_slc1host_int_clr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slc0host_func1_int_ena::R), [`W`](host_slc0host_func1_int_ena::W)."]
pub type HOST_SLC0HOST_FUNC1_INT_ENA =
    crate::Reg<host_slc0host_func1_int_ena::HOST_SLC0HOST_FUNC1_INT_ENA_SPEC>;
#[doc = ""]
pub mod host_slc0host_func1_int_ena;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slc1host_func1_int_ena::R), [`W`](host_slc1host_func1_int_ena::W)."]
pub type HOST_SLC1HOST_FUNC1_INT_ENA =
    crate::Reg<host_slc1host_func1_int_ena::HOST_SLC1HOST_FUNC1_INT_ENA_SPEC>;
#[doc = ""]
pub mod host_slc1host_func1_int_ena;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slc0host_func2_int_ena::R), [`W`](host_slc0host_func2_int_ena::W)."]
pub type HOST_SLC0HOST_FUNC2_INT_ENA =
    crate::Reg<host_slc0host_func2_int_ena::HOST_SLC0HOST_FUNC2_INT_ENA_SPEC>;
#[doc = ""]
pub mod host_slc0host_func2_int_ena;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slc1host_func2_int_ena::R), [`W`](host_slc1host_func2_int_ena::W)."]
pub type HOST_SLC1HOST_FUNC2_INT_ENA =
    crate::Reg<host_slc1host_func2_int_ena::HOST_SLC1HOST_FUNC2_INT_ENA_SPEC>;
#[doc = ""]
pub mod host_slc1host_func2_int_ena;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slc0host_int_ena::R), [`W`](host_slc0host_int_ena::W)."]
pub type HOST_SLC0HOST_INT_ENA = crate::Reg<host_slc0host_int_ena::HOST_SLC0HOST_INT_ENA_SPEC>;
#[doc = ""]
pub mod host_slc0host_int_ena;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slc1host_int_ena::R), [`W`](host_slc1host_int_ena::W)."]
pub type HOST_SLC1HOST_INT_ENA = crate::Reg<host_slc1host_int_ena::HOST_SLC1HOST_INT_ENA_SPEC>;
#[doc = ""]
pub mod host_slc1host_int_ena;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slc0host_rx_infor::R), [`W`](host_slc0host_rx_infor::W)."]
pub type HOST_SLC0HOST_RX_INFOR = crate::Reg<host_slc0host_rx_infor::HOST_SLC0HOST_RX_INFOR_SPEC>;
#[doc = ""]
pub mod host_slc0host_rx_infor;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slc1host_rx_infor::R), [`W`](host_slc1host_rx_infor::W)."]
pub type HOST_SLC1HOST_RX_INFOR = crate::Reg<host_slc1host_rx_infor::HOST_SLC1HOST_RX_INFOR_SPEC>;
#[doc = ""]
pub mod host_slc1host_rx_infor;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slc0host_len_wd::R), [`W`](host_slc0host_len_wd::W)."]
pub type HOST_SLC0HOST_LEN_WD = crate::Reg<host_slc0host_len_wd::HOST_SLC0HOST_LEN_WD_SPEC>;
#[doc = ""]
pub mod host_slc0host_len_wd;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slc_apbwin_wdata::R), [`W`](host_slc_apbwin_wdata::W)."]
pub type HOST_SLC_APBWIN_WDATA = crate::Reg<host_slc_apbwin_wdata::HOST_SLC_APBWIN_WDATA_SPEC>;
#[doc = ""]
pub mod host_slc_apbwin_wdata;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slc_apbwin_conf::R), [`W`](host_slc_apbwin_conf::W)."]
pub type HOST_SLC_APBWIN_CONF = crate::Reg<host_slc_apbwin_conf::HOST_SLC_APBWIN_CONF_SPEC>;
#[doc = ""]
pub mod host_slc_apbwin_conf;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slc_apbwin_rdata::R)."]
pub type HOST_SLC_APBWIN_RDATA = crate::Reg<host_slc_apbwin_rdata::HOST_SLC_APBWIN_RDATA_SPEC>;
#[doc = ""]
pub mod host_slc_apbwin_rdata;
#[doc = "Read-write, reset value `0x0003_c044`. Fields: [`R`](host_slchost_rdclr0::R), [`W`](host_slchost_rdclr0::W)."]
pub type HOST_SLCHOST_RDCLR0 = crate::Reg<host_slchost_rdclr0::HOST_SLCHOST_RDCLR0_SPEC>;
#[doc = ""]
pub mod host_slchost_rdclr0;
#[doc = "Read-write, reset value `0x0003_c1e0`. Fields: [`R`](host_slchost_rdclr1::R), [`W`](host_slchost_rdclr1::W)."]
pub type HOST_SLCHOST_RDCLR1 = crate::Reg<host_slchost_rdclr1::HOST_SLCHOST_RDCLR1_SPEC>;
#[doc = ""]
pub mod host_slchost_rdclr1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slc0host_int_ena1::R), [`W`](host_slc0host_int_ena1::W)."]
pub type HOST_SLC0HOST_INT_ENA1 = crate::Reg<host_slc0host_int_ena1::HOST_SLC0HOST_INT_ENA1_SPEC>;
#[doc = ""]
pub mod host_slc0host_int_ena1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slc1host_int_ena1::R), [`W`](host_slc1host_int_ena1::W)."]
pub type HOST_SLC1HOST_INT_ENA1 = crate::Reg<host_slc1host_int_ena1::HOST_SLC1HOST_INT_ENA1_SPEC>;
#[doc = ""]
pub mod host_slc1host_int_ena1;
#[doc = "Read-write, reset value `0x1602_2500`. Fields: [`R`](host_slchostdate::R), [`W`](host_slchostdate::W)."]
pub type HOST_SLCHOSTDATE = crate::Reg<host_slchostdate::HOST_SLCHOSTDATE_SPEC>;
#[doc = ""]
pub mod host_slchostdate;
#[doc = "Read-write, reset value `0x0600`. Fields: [`R`](host_slchostid::R), [`W`](host_slchostid::W)."]
pub type HOST_SLCHOSTID = crate::Reg<host_slchostid::HOST_SLCHOSTID_SPEC>;
#[doc = ""]
pub mod host_slchostid;
#[doc = "Read-write, reset value `0`. Fields: [`R`](host_slchost_conf::R), [`W`](host_slchost_conf::W)."]
pub type HOST_SLCHOST_CONF = crate::Reg<host_slchost_conf::HOST_SLCHOST_CONF_SPEC>;
#[doc = ""]
pub mod host_slchost_conf;
#[doc = "Read-only, reset value `0`. Fields: [`R`](host_slchost_inf_st::R)."]
pub type HOST_SLCHOST_INF_ST = crate::Reg<host_slchost_inf_st::HOST_SLCHOST_INF_ST_SPEC>;
#[doc = ""]
pub mod host_slchost_inf_st;
