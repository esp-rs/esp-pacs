#[doc = "Register `CAP_TIMER_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CAP_TIMER_CFG` writer"]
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
    pub fn timer_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn synci_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:4"]
    #[inline(always)]
    pub fn synci_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 7) as u8)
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
    pub fn timer_en(&mut self) -> crate::BitWriter<'_, CAP_TIMER_CFG_SPEC> {
        <crate::BitWriter<'_, CAP_TIMER_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn synci_en(&mut self) -> crate::BitWriter<'_, CAP_TIMER_CFG_SPEC> {
        <crate::BitWriter<'_, CAP_TIMER_CFG_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:4"]
    #[inline(always)]
    pub fn synci_sel(&mut self) -> crate::FieldWriter<'_, CAP_TIMER_CFG_SPEC, 3> {
        <crate::FieldWriter<'_, CAP_TIMER_CFG_SPEC, 3>>::new(self, 2)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn sync_sw(&mut self) -> crate::BitWriter<'_, CAP_TIMER_CFG_SPEC> {
        <crate::BitWriter<'_, CAP_TIMER_CFG_SPEC>>::new(self, 5)
    }
}
#[doc = "`CAP_TIMER_CFG` register"]
pub struct CAP_TIMER_CFG_SPEC;
unsafe impl crate::RegisterSpec for CAP_TIMER_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
