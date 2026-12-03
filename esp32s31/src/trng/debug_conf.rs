#[doc = "Register `DEBUG_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DEBUG_CONF` writer"]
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
    #[doc = "Bits 1:16 - startup limit"]
    #[inline(always)]
    pub fn startup_test_limit(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 1) & 0xffff) as u16)
    }
    #[doc = "Bits 17:24 - debug data"]
    #[inline(always)]
    pub fn debug_data(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0xff) as u8)
    }
    #[doc = "Bit 25 - 1 for debug mode 0 for nomarl mode"]
    #[inline(always)]
    pub fn debug_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bits 26:28 - error code"]
    #[inline(always)]
    pub fn health_test_error_code(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 7) as u8)
    }
    #[doc = "Bit 30 - health test bypass"]
    #[inline(always)]
    pub fn health_test_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - startup start"]
    #[inline(always)]
    pub fn startup_test_start(&mut self) -> crate::BitWriter<'_, DEBUG_CONF_SPEC> {
        <crate::BitWriter<'_, DEBUG_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:16 - startup limit"]
    #[inline(always)]
    pub fn startup_test_limit(&mut self) -> crate::FieldWriter<'_, DEBUG_CONF_SPEC, 16, u16> {
        <crate::FieldWriter<'_, DEBUG_CONF_SPEC, 16, u16>>::new(self, 1)
    }
    #[doc = "Bit 25 - 1 for debug mode 0 for nomarl mode"]
    #[inline(always)]
    pub fn debug_mode(&mut self) -> crate::BitWriter<'_, DEBUG_CONF_SPEC> {
        <crate::BitWriter<'_, DEBUG_CONF_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 29 - health test end"]
    #[inline(always)]
    pub fn health_test_end(&mut self) -> crate::BitWriter<'_, DEBUG_CONF_SPEC> {
        <crate::BitWriter<'_, DEBUG_CONF_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - health test bypass"]
    #[inline(always)]
    pub fn health_test_bypass(&mut self) -> crate::BitWriter<'_, DEBUG_CONF_SPEC> {
        <crate::BitWriter<'_, DEBUG_CONF_SPEC>>::new(self, 30)
    }
}
#[doc = "`DEBUG_CONF` register"]
pub struct DEBUG_CONF_SPEC;
unsafe impl crate::RegisterSpec for DEBUG_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0800;
}
