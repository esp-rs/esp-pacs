#[doc = "Register `SLAVE1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLAVE1` writer"]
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
    #[doc = "Bits 0:17 - Configures the transferred data bit length in SPI slave full-/half-duplex modes."]
    #[inline(always)]
    pub fn slv_data_bitlen(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0003_ffff)
    }
    #[doc = "Bits 18:25 - Configures the command value in slave mode."]
    #[inline(always)]
    pub fn slv_last_command(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0xff) as u8)
    }
    #[doc = "Bits 26:31 - Configures the address value in slave mode."]
    #[inline(always)]
    pub fn slv_last_addr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:17 - Configures the transferred data bit length in SPI slave full-/half-duplex modes."]
    #[inline(always)]
    pub fn slv_data_bitlen(&mut self) -> crate::FieldWriter<'_, SLAVE1_SPEC, 18, u32> {
        <crate::FieldWriter<'_, SLAVE1_SPEC, 18, u32>>::new(self, 0)
    }
    #[doc = "Bits 18:25 - Configures the command value in slave mode."]
    #[inline(always)]
    pub fn slv_last_command(&mut self) -> crate::FieldWriter<'_, SLAVE1_SPEC, 8> {
        <crate::FieldWriter<'_, SLAVE1_SPEC, 8>>::new(self, 18)
    }
    #[doc = "Bits 26:31 - Configures the address value in slave mode."]
    #[inline(always)]
    pub fn slv_last_addr(&mut self) -> crate::FieldWriter<'_, SLAVE1_SPEC, 6> {
        <crate::FieldWriter<'_, SLAVE1_SPEC, 6>>::new(self, 26)
    }
}
#[doc = "`SLAVE1` register"]
pub struct SLAVE1_SPEC;
unsafe impl crate::RegisterSpec for SLAVE1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
