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
    #[doc = "0x40 - Configure slave addresses 0-1 of RTC I2C"]
    #[inline(always)]
    pub const fn sar_slave_addr1(self) -> SAR_SLAVE_ADDR1 {
        unsafe { <SAR_SLAVE_ADDR1>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Configure slave addresses 2-3 of RTC I2C"]
    #[inline(always)]
    pub const fn sar_slave_addr2(self) -> SAR_SLAVE_ADDR2 {
        unsafe { <SAR_SLAVE_ADDR2>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Configure slave addresses 4-5 of RTC I2C"]
    #[inline(always)]
    pub const fn sar_slave_addr3(self) -> SAR_SLAVE_ADDR3 {
        unsafe { <SAR_SLAVE_ADDR3>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Configure slave addresses 6-7 of RTC I2C"]
    #[inline(always)]
    pub const fn sar_slave_addr4(self) -> SAR_SLAVE_ADDR4 {
        unsafe { <SAR_SLAVE_ADDR4>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x58 - Configure RTC I2C transmission"]
    #[inline(always)]
    pub const fn sar_i2c_ctrl(self) -> SAR_I2C_CTRL {
        unsafe { <SAR_I2C_CTRL>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x128 - Interrupt raw bit of ULP-RISCV"]
    #[inline(always)]
    pub const fn sar_cocpu_int_raw(self) -> SAR_COCPU_INT_RAW {
        unsafe { <SAR_COCPU_INT_RAW>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - Interrupt enable bit of ULP-RISCV"]
    #[inline(always)]
    pub const fn sar_cocpu_int_ena(self) -> SAR_COCPU_INT_ENA {
        unsafe { <SAR_COCPU_INT_ENA>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - Interrupt status bit of ULP-RISCV"]
    #[inline(always)]
    pub const fn sar_cocpu_int_st(self) -> SAR_COCPU_INT_ST {
        unsafe { <SAR_COCPU_INT_ST>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - Interrupt clear bit of ULP-RISCV"]
    #[inline(always)]
    pub const fn sar_cocpu_int_clr(self) -> SAR_COCPU_INT_CLR {
        unsafe { <SAR_COCPU_INT_CLR>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
}
#[doc = "Configure slave addresses 0-1 of RTC I2C\n\nRead-write, reset value `0`. Fields: [`R`](sar_slave_addr1::R), [`W`](sar_slave_addr1::W)."]
pub type SAR_SLAVE_ADDR1 = crate::Reg<sar_slave_addr1::SAR_SLAVE_ADDR1_SPEC>;
#[doc = "Configure slave addresses 0-1 of RTC I2C"]
pub mod sar_slave_addr1;
#[doc = "Configure slave addresses 2-3 of RTC I2C\n\nRead-write, reset value `0`. Fields: [`R`](sar_slave_addr2::R), [`W`](sar_slave_addr2::W)."]
pub type SAR_SLAVE_ADDR2 = crate::Reg<sar_slave_addr2::SAR_SLAVE_ADDR2_SPEC>;
#[doc = "Configure slave addresses 2-3 of RTC I2C"]
pub mod sar_slave_addr2;
#[doc = "Configure slave addresses 4-5 of RTC I2C\n\nRead-write, reset value `0`. Fields: [`R`](sar_slave_addr3::R), [`W`](sar_slave_addr3::W)."]
pub type SAR_SLAVE_ADDR3 = crate::Reg<sar_slave_addr3::SAR_SLAVE_ADDR3_SPEC>;
#[doc = "Configure slave addresses 4-5 of RTC I2C"]
pub mod sar_slave_addr3;
#[doc = "Configure slave addresses 6-7 of RTC I2C\n\nRead-write, reset value `0`. Fields: [`R`](sar_slave_addr4::R), [`W`](sar_slave_addr4::W)."]
pub type SAR_SLAVE_ADDR4 = crate::Reg<sar_slave_addr4::SAR_SLAVE_ADDR4_SPEC>;
#[doc = "Configure slave addresses 6-7 of RTC I2C"]
pub mod sar_slave_addr4;
#[doc = "Configure RTC I2C transmission\n\nRead-write, reset value `0`. Fields: [`R`](sar_i2c_ctrl::R), [`W`](sar_i2c_ctrl::W)."]
pub type SAR_I2C_CTRL = crate::Reg<sar_i2c_ctrl::SAR_I2C_CTRL_SPEC>;
#[doc = "Configure RTC I2C transmission"]
pub mod sar_i2c_ctrl;
#[doc = "Interrupt raw bit of ULP-RISCV\n\nRead-only, reset value `0`. Fields: [`R`](sar_cocpu_int_raw::R)."]
pub type SAR_COCPU_INT_RAW = crate::Reg<sar_cocpu_int_raw::SAR_COCPU_INT_RAW_SPEC>;
#[doc = "Interrupt raw bit of ULP-RISCV"]
pub mod sar_cocpu_int_raw;
#[doc = "Interrupt enable bit of ULP-RISCV\n\nRead-write, reset value `0`. Fields: [`R`](sar_cocpu_int_ena::R), [`W`](sar_cocpu_int_ena::W)."]
pub type SAR_COCPU_INT_ENA = crate::Reg<sar_cocpu_int_ena::SAR_COCPU_INT_ENA_SPEC>;
#[doc = "Interrupt enable bit of ULP-RISCV"]
pub mod sar_cocpu_int_ena;
#[doc = "Interrupt status bit of ULP-RISCV\n\nRead-only, reset value `0`. Fields: [`R`](sar_cocpu_int_st::R)."]
pub type SAR_COCPU_INT_ST = crate::Reg<sar_cocpu_int_st::SAR_COCPU_INT_ST_SPEC>;
#[doc = "Interrupt status bit of ULP-RISCV"]
pub mod sar_cocpu_int_st;
#[doc = "Interrupt clear bit of ULP-RISCV\n\nWrite-only, reset value `0`. Fields: [`W`](sar_cocpu_int_clr::W)."]
pub type SAR_COCPU_INT_CLR = crate::Reg<sar_cocpu_int_clr::SAR_COCPU_INT_CLR_SPEC>;
#[doc = "Interrupt clear bit of ULP-RISCV"]
pub mod sar_cocpu_int_clr;
