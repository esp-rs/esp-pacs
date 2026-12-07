#[doc = "Register `EXT_WAKEUP_CNTL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EXT_WAKEUP_CNTL1` writer"]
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
    #[doc = "Bits 0:15 - get external wakeup status bitmap"]
    #[inline(always)]
    pub fn ext_wakeup_status(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 31 - enable external filter or not 1: enable 0: disable"]
    #[inline(always)]
    pub fn ext_wakeup_filter(&self) -> crate::BitReader {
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
    #[doc = "Bit 30 - clear external wakeup status 1: clear 0: no operation"]
    #[inline(always)]
    pub fn ext_wakeup_status_clr(&mut self) -> crate::BitWriter<'_, EXT_WAKEUP_CNTL1_SPEC> {
        <crate::BitWriter<'_, EXT_WAKEUP_CNTL1_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - enable external filter or not 1: enable 0: disable"]
    #[inline(always)]
    pub fn ext_wakeup_filter(&mut self) -> crate::BitWriter<'_, EXT_WAKEUP_CNTL1_SPEC> {
        <crate::BitWriter<'_, EXT_WAKEUP_CNTL1_SPEC>>::new(self, 31)
    }
}
#[doc = "`EXT_WAKEUP_CNTL1` register"]
pub struct EXT_WAKEUP_CNTL1_SPEC;
unsafe impl crate::RegisterSpec for EXT_WAKEUP_CNTL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
