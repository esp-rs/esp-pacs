#[doc = "Register `BLEINTCNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLEINTCNTL` writer"]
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
    #[doc = "Bit 0 - 625μs base time (for active modes) interrupt mask"]
    #[inline(always)]
    pub fn cscntintmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - RX interrupt mask"]
    #[inline(always)]
    pub fn rxintmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Sleep mode interrupt mask"]
    #[inline(always)]
    pub fn slpintmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - End of event (adv, scan, conn) interrupt mask"]
    #[inline(always)]
    pub fn eventintmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Encryption engine interrupt mask"]
    #[inline(always)]
    pub fn cryptintmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Error interrupt mask"]
    #[inline(always)]
    pub fn errorintmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Gross target timer interrupt mask"]
    #[inline(always)]
    pub fn grosstgtimintmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Fine target timer interrupt mask"]
    #[inline(always)]
    pub fn finetgtimintmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - End of event/anticipated pre-fetch abort interrupt mask"]
    #[inline(always)]
    pub fn eventapfaintmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Software triggered interrupt mask"]
    #[inline(always)]
    pub fn swintmsk(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - 625μs base time (for active modes) interrupt mask"]
    #[inline(always)]
    pub fn cscntintmsk(&mut self) -> crate::BitWriter<'_, BLEINTCNTL_SPEC> {
        <crate::BitWriter<'_, BLEINTCNTL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - RX interrupt mask"]
    #[inline(always)]
    pub fn rxintmsk(&mut self) -> crate::BitWriter<'_, BLEINTCNTL_SPEC> {
        <crate::BitWriter<'_, BLEINTCNTL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Sleep mode interrupt mask"]
    #[inline(always)]
    pub fn slpintmsk(&mut self) -> crate::BitWriter<'_, BLEINTCNTL_SPEC> {
        <crate::BitWriter<'_, BLEINTCNTL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - End of event (adv, scan, conn) interrupt mask"]
    #[inline(always)]
    pub fn eventintmsk(&mut self) -> crate::BitWriter<'_, BLEINTCNTL_SPEC> {
        <crate::BitWriter<'_, BLEINTCNTL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Encryption engine interrupt mask"]
    #[inline(always)]
    pub fn cryptintmsk(&mut self) -> crate::BitWriter<'_, BLEINTCNTL_SPEC> {
        <crate::BitWriter<'_, BLEINTCNTL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Error interrupt mask"]
    #[inline(always)]
    pub fn errorintmsk(&mut self) -> crate::BitWriter<'_, BLEINTCNTL_SPEC> {
        <crate::BitWriter<'_, BLEINTCNTL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Gross target timer interrupt mask"]
    #[inline(always)]
    pub fn grosstgtimintmsk(&mut self) -> crate::BitWriter<'_, BLEINTCNTL_SPEC> {
        <crate::BitWriter<'_, BLEINTCNTL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Fine target timer interrupt mask"]
    #[inline(always)]
    pub fn finetgtimintmsk(&mut self) -> crate::BitWriter<'_, BLEINTCNTL_SPEC> {
        <crate::BitWriter<'_, BLEINTCNTL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - End of event/anticipated pre-fetch abort interrupt mask"]
    #[inline(always)]
    pub fn eventapfaintmsk(&mut self) -> crate::BitWriter<'_, BLEINTCNTL_SPEC> {
        <crate::BitWriter<'_, BLEINTCNTL_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Software triggered interrupt mask"]
    #[inline(always)]
    pub fn swintmsk(&mut self) -> crate::BitWriter<'_, BLEINTCNTL_SPEC> {
        <crate::BitWriter<'_, BLEINTCNTL_SPEC>>::new(self, 9)
    }
}
#[doc = "`BLEINTCNTL` register"]
pub struct BLEINTCNTL_SPEC;
unsafe impl crate::RegisterSpec for BLEINTCNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
