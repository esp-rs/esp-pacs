#[doc = "Register `RCD_PDEBUGENABLE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RCD_PDEBUGENABLE` writer"]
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
    #[doc = "Bit 0 - Core0 Pdebugenable,set 1 to open core0 Pdebug interface,then can get core0 PC"]
    #[inline(always)]
    pub fn rcd_pdebugenable(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Core0 Pdebugenable,set 1 to open core0 Pdebug interface,then can get core0 PC"]
    #[inline(always)]
    pub fn rcd_pdebugenable(&mut self) -> crate::BitWriter<'_, RCD_PDEBUGENABLE_SPEC> {
        <crate::BitWriter<'_, RCD_PDEBUGENABLE_SPEC>>::new(self, 0)
    }
}
#[doc = "`RCD_PDEBUGENABLE` register"]
pub struct RCD_PDEBUGENABLE_SPEC;
unsafe impl crate::RegisterSpec for RCD_PDEBUGENABLE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
