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
    #[doc = "0x00 - apb registers auto clock gating reg"]
    #[inline(always)]
    pub const fn clk_en0(self) -> CLK_EN0 {
        unsafe { <CLK_EN0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x1c - IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
    #[inline(always)]
    pub const fn psram_d_pin0(self) -> PSRAM_D_PIN0 {
        unsafe { <PSRAM_D_PIN0>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
    #[inline(always)]
    pub const fn psram_q_pin0(self) -> PSRAM_Q_PIN0 {
        unsafe { <PSRAM_Q_PIN0>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
    #[inline(always)]
    pub const fn psram_wp_pin0(self) -> PSRAM_WP_PIN0 {
        unsafe { <PSRAM_WP_PIN0>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
    #[inline(always)]
    pub const fn psram_hold_pin0(self) -> PSRAM_HOLD_PIN0 {
        unsafe { <PSRAM_HOLD_PIN0>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
    #[inline(always)]
    pub const fn psram_dq4_pin0(self) -> PSRAM_DQ4_PIN0 {
        unsafe { <PSRAM_DQ4_PIN0>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
    #[inline(always)]
    pub const fn psram_dq5_pin0(self) -> PSRAM_DQ5_PIN0 {
        unsafe { <PSRAM_DQ5_PIN0>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
    #[inline(always)]
    pub const fn psram_dq6_pin0(self) -> PSRAM_DQ6_PIN0 {
        unsafe { <PSRAM_DQ6_PIN0>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
    #[inline(always)]
    pub const fn psram_dq7_pin0(self) -> PSRAM_DQ7_PIN0 {
        unsafe { <PSRAM_DQ7_PIN0>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
    #[inline(always)]
    pub const fn psram_dqs_0_pin0(self) -> PSRAM_DQS_0_PIN0 {
        unsafe { <PSRAM_DQS_0_PIN0>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
    #[inline(always)]
    pub const fn psram_ck_pin0(self) -> PSRAM_CK_PIN0 {
        unsafe { <PSRAM_CK_PIN0>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
    #[inline(always)]
    pub const fn psram_cs_pin0(self) -> PSRAM_CS_PIN0 {
        unsafe { <PSRAM_CS_PIN0>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
    #[inline(always)]
    pub const fn psram_dq8_pin0(self) -> PSRAM_DQ8_PIN0 {
        unsafe { <PSRAM_DQ8_PIN0>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
    #[inline(always)]
    pub const fn psram_dq9_pin0(self) -> PSRAM_DQ9_PIN0 {
        unsafe { <PSRAM_DQ9_PIN0>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
    #[inline(always)]
    pub const fn psram_dq10_pin0(self) -> PSRAM_DQ10_PIN0 {
        unsafe { <PSRAM_DQ10_PIN0>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
    #[inline(always)]
    pub const fn psram_dq11_pin0(self) -> PSRAM_DQ11_PIN0 {
        unsafe { <PSRAM_DQ11_PIN0>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
    #[inline(always)]
    pub const fn psram_dq12_pin0(self) -> PSRAM_DQ12_PIN0 {
        unsafe { <PSRAM_DQ12_PIN0>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
    #[inline(always)]
    pub const fn psram_dq13_pin0(self) -> PSRAM_DQ13_PIN0 {
        unsafe { <PSRAM_DQ13_PIN0>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
    #[inline(always)]
    pub const fn psram_dq14_pin0(self) -> PSRAM_DQ14_PIN0 {
        unsafe { <PSRAM_DQ14_PIN0>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
    #[inline(always)]
    pub const fn psram_dq15_pin0(self) -> PSRAM_DQ15_PIN0 {
        unsafe { <PSRAM_DQ15_PIN0>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
    #[inline(always)]
    pub const fn psram_dqs_1_pin0(self) -> PSRAM_DQS_1_PIN0 {
        unsafe { <PSRAM_DQS_1_PIN0>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
}
#[doc = "apb registers auto clock gating reg\n\nRead-write, reset value `0x01`. Fields: [`R`](clk_en0::R), [`W`](clk_en0::W)."]
pub type CLK_EN0 = crate::Reg<clk_en0::CLK_EN0_SPEC>;
#[doc = "apb registers auto clock gating reg"]
pub mod clk_en0;
#[doc = "IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG\n\nRead-write, reset value `0x4000`. Fields: [`R`](psram_d_pin0::R), [`W`](psram_d_pin0::W)."]
pub type PSRAM_D_PIN0 = crate::Reg<psram_d_pin0::PSRAM_D_PIN0_SPEC>;
#[doc = "IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
pub mod psram_d_pin0;
pub use psram_d_pin0 as psram_q_pin0;
pub use psram_d_pin0 as psram_wp_pin0;
pub use psram_d_pin0 as psram_hold_pin0;
pub use psram_d_pin0 as psram_dq4_pin0;
pub use psram_d_pin0 as psram_dq5_pin0;
pub use psram_d_pin0 as psram_dq6_pin0;
pub use psram_d_pin0 as psram_dq7_pin0;
pub use PSRAM_D_PIN0 as PSRAM_Q_PIN0;
pub use PSRAM_D_PIN0 as PSRAM_WP_PIN0;
pub use PSRAM_D_PIN0 as PSRAM_HOLD_PIN0;
pub use PSRAM_D_PIN0 as PSRAM_DQ4_PIN0;
pub use PSRAM_D_PIN0 as PSRAM_DQ5_PIN0;
pub use PSRAM_D_PIN0 as PSRAM_DQ6_PIN0;
pub use PSRAM_D_PIN0 as PSRAM_DQ7_PIN0;
#[doc = "IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG\n\nRead-write, reset value `0x0002_0000`. Fields: [`R`](psram_dqs_0_pin0::R), [`W`](psram_dqs_0_pin0::W)."]
pub type PSRAM_DQS_0_PIN0 = crate::Reg<psram_dqs_0_pin0::PSRAM_DQS_0_PIN0_SPEC>;
#[doc = "IOMUX_MSPI_PIN_PSRAM_D_PIN0_REG"]
pub mod psram_dqs_0_pin0;
pub use psram_d_pin0 as psram_ck_pin0;
pub use psram_d_pin0 as psram_cs_pin0;
pub use psram_d_pin0 as psram_dq8_pin0;
pub use psram_d_pin0 as psram_dq9_pin0;
pub use psram_d_pin0 as psram_dq10_pin0;
pub use psram_d_pin0 as psram_dq11_pin0;
pub use psram_d_pin0 as psram_dq12_pin0;
pub use psram_d_pin0 as psram_dq13_pin0;
pub use psram_d_pin0 as psram_dq14_pin0;
pub use psram_d_pin0 as psram_dq15_pin0;
pub use psram_dqs_0_pin0 as psram_dqs_1_pin0;
pub use PSRAM_DQS_0_PIN0 as PSRAM_DQS_1_PIN0;
pub use PSRAM_D_PIN0 as PSRAM_CK_PIN0;
pub use PSRAM_D_PIN0 as PSRAM_CS_PIN0;
pub use PSRAM_D_PIN0 as PSRAM_DQ8_PIN0;
pub use PSRAM_D_PIN0 as PSRAM_DQ9_PIN0;
pub use PSRAM_D_PIN0 as PSRAM_DQ10_PIN0;
pub use PSRAM_D_PIN0 as PSRAM_DQ11_PIN0;
pub use PSRAM_D_PIN0 as PSRAM_DQ12_PIN0;
pub use PSRAM_D_PIN0 as PSRAM_DQ13_PIN0;
pub use PSRAM_D_PIN0 as PSRAM_DQ14_PIN0;
pub use PSRAM_D_PIN0 as PSRAM_DQ15_PIN0;
