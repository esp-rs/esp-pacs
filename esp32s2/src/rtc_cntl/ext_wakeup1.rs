#[doc = "Register `EXT_WAKEUP1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EXT_WAKEUP1` writer"]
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
    #[doc = "Bits 0:21 - Selects a RTC GPIO to be the EXT1 wakeup source."]
    #[inline(always)]
    pub fn sel(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:21 - Selects a RTC GPIO to be the EXT1 wakeup source."]
    #[inline(always)]
    pub fn sel(&mut self) -> crate::FieldWriter<'_, EXT_WAKEUP1_SPEC, 22, u32> {
        <crate::FieldWriter<'_, EXT_WAKEUP1_SPEC, 22, u32>>::new(self, 0)
    }
    #[doc = "Bit 22 - Clears the EXT1 wakeup status."]
    #[inline(always)]
    pub fn status_clr(&mut self) -> crate::BitWriter<'_, EXT_WAKEUP1_SPEC> {
        <crate::BitWriter<'_, EXT_WAKEUP1_SPEC>>::new(self, 22)
    }
}
#[doc = "`EXT_WAKEUP1` register"]
pub struct EXT_WAKEUP1_SPEC;
unsafe impl crate::RegisterSpec for EXT_WAKEUP1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
