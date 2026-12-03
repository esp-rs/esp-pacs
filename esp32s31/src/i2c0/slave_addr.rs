#[doc = "Register `SLAVE_ADDR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLAVE_ADDR` writer"]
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
    #[doc = "Bits 0:14 - Configures the slave address of the I2C slave.\\\\"]
    #[inline(always)]
    pub fn slave_addr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x7fff) as u16)
    }
    #[doc = "Bit 31 - Configures whether to enable the slave 10-bit addressing mode in Master mode.\\\\ 0: No effect \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn addr_10bit_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:14 - Configures the slave address of the I2C slave.\\\\"]
    #[inline(always)]
    pub fn slave_addr(&mut self) -> crate::FieldWriter<'_, SLAVE_ADDR_SPEC, 15, u16> {
        <crate::FieldWriter<'_, SLAVE_ADDR_SPEC, 15, u16>>::new(self, 0)
    }
    #[doc = "Bit 31 - Configures whether to enable the slave 10-bit addressing mode in Master mode.\\\\ 0: No effect \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn addr_10bit_en(&mut self) -> crate::BitWriter<'_, SLAVE_ADDR_SPEC> {
        <crate::BitWriter<'_, SLAVE_ADDR_SPEC>>::new(self, 31)
    }
}
#[doc = "`SLAVE_ADDR` register"]
pub struct SLAVE_ADDR_SPEC;
unsafe impl crate::RegisterSpec for SLAVE_ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
