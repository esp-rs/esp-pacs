#[doc = "Register `cali_conf` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `cali_conf` writer"]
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
    #[doc = "Bits 0:9"]
    #[inline(always)]
    pub fn cali_rtc_max(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn cali_start(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:9"]
    #[inline(always)]
    pub fn cali_rtc_max(&mut self) -> crate::FieldWriter<'_, CALI_CONF_SPEC, 10, u16> {
        <crate::FieldWriter<'_, CALI_CONF_SPEC, 10, u16>>::new(self, 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn cali_start(&mut self) -> crate::BitWriter<'_, CALI_CONF_SPEC> {
        <crate::BitWriter<'_, CALI_CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`cali_conf` register"]
pub struct CALI_CONF_SPEC;
unsafe impl crate::RegisterSpec for CALI_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
