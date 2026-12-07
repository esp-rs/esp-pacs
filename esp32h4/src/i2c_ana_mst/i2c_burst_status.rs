#[doc = "Register `I2C_BURST_STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `I2C_BURST_STATUS` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn i2c_mst_burst_done(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn i2c_mst0_burst_err_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn i2c_mst1_burst_err_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 20:31"]
    #[inline(always)]
    pub fn i2c_mst_burst_timeout_cnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 20) & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn i2c_mst_burst_done(&mut self) -> crate::BitWriter<'_, I2C_BURST_STATUS_SPEC> {
        <crate::BitWriter<'_, I2C_BURST_STATUS_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn i2c_mst0_burst_err_flag(&mut self) -> crate::BitWriter<'_, I2C_BURST_STATUS_SPEC> {
        <crate::BitWriter<'_, I2C_BURST_STATUS_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn i2c_mst1_burst_err_flag(&mut self) -> crate::BitWriter<'_, I2C_BURST_STATUS_SPEC> {
        <crate::BitWriter<'_, I2C_BURST_STATUS_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 20:31"]
    #[inline(always)]
    pub fn i2c_mst_burst_timeout_cnt(
        &mut self,
    ) -> crate::FieldWriter<'_, I2C_BURST_STATUS_SPEC, 12, u16> {
        <crate::FieldWriter<'_, I2C_BURST_STATUS_SPEC, 12, u16>>::new(self, 20)
    }
}
#[doc = "`I2C_BURST_STATUS` register"]
pub struct I2C_BURST_STATUS_SPEC;
unsafe impl crate::RegisterSpec for I2C_BURST_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4000_0000;
}
