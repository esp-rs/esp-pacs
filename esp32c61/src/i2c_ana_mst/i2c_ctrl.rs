#[doc = "Register `I2C%s_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `I2C%s_CTRL` writer"]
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
    #[doc = "Bits 0:7 - Configures the slave address"]
    #[inline(always)]
    pub fn slave_addr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Configures the slave register address"]
    #[inline(always)]
    pub fn slave_reg_addr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - Configures the transmitted data"]
    #[inline(always)]
    pub fn data(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 24 - Configures the read/write operation"]
    #[inline(always)]
    pub fn read_write(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Represents whether I2C0 is currently transferring data"]
    #[inline(always)]
    pub fn busy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - Configures the slave address"]
    #[inline(always)]
    pub fn slave_addr(&mut self) -> crate::FieldWriter<'_, I2C_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, I2C_CTRL_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - Configures the slave register address"]
    #[inline(always)]
    pub fn slave_reg_addr(&mut self) -> crate::FieldWriter<'_, I2C_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, I2C_CTRL_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - Configures the transmitted data"]
    #[inline(always)]
    pub fn data(&mut self) -> crate::FieldWriter<'_, I2C_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, I2C_CTRL_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bit 24 - Configures the read/write operation"]
    #[inline(always)]
    pub fn read_write(&mut self) -> crate::BitWriter<'_, I2C_CTRL_SPEC> {
        <crate::BitWriter<'_, I2C_CTRL_SPEC>>::new(self, 24)
    }
}
#[doc = "`I2C%s_CTRL` register"]
pub struct I2C_CTRL_SPEC;
unsafe impl crate::RegisterSpec for I2C_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
