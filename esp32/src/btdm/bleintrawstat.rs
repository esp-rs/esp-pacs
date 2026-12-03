#[doc = "Register `BLEINTRAWSTAT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLEINTRAWSTAT` writer"]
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
    #[doc = "Bit 0 - 625μs base time reference interrupt raw status"]
    #[inline(always)]
    pub fn cscntintrawstat(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Packet RX interrupt raw status"]
    #[inline(always)]
    pub fn rxintrawstat(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Sleep mode interrupt raw status"]
    #[inline(always)]
    pub fn slpintrawstat(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - End of event interrupt raw status"]
    #[inline(always)]
    pub fn eventintrawstat(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Encryption engine interrupt raw status"]
    #[inline(always)]
    pub fn cryptintrawstat(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Error interrupt raw status"]
    #[inline(always)]
    pub fn errorintrawstat(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Gross target timer interrupt raw status"]
    #[inline(always)]
    pub fn grosstgtimintrawstat(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Fine target timer interrupt raw status"]
    #[inline(always)]
    pub fn finetgtimintrawstat(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - End of event/anticipated pre-fetch abort interrupt raw status"]
    #[inline(always)]
    pub fn eventapfaintrawstat(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Software triggered interrupt raw status"]
    #[inline(always)]
    pub fn swintrawstat(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - 625μs base time reference interrupt raw status"]
    #[inline(always)]
    pub fn cscntintrawstat(&mut self) -> crate::BitWriter<'_, BLEINTRAWSTAT_SPEC> {
        <crate::BitWriter<'_, BLEINTRAWSTAT_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Packet RX interrupt raw status"]
    #[inline(always)]
    pub fn rxintrawstat(&mut self) -> crate::BitWriter<'_, BLEINTRAWSTAT_SPEC> {
        <crate::BitWriter<'_, BLEINTRAWSTAT_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Sleep mode interrupt raw status"]
    #[inline(always)]
    pub fn slpintrawstat(&mut self) -> crate::BitWriter<'_, BLEINTRAWSTAT_SPEC> {
        <crate::BitWriter<'_, BLEINTRAWSTAT_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - End of event interrupt raw status"]
    #[inline(always)]
    pub fn eventintrawstat(&mut self) -> crate::BitWriter<'_, BLEINTRAWSTAT_SPEC> {
        <crate::BitWriter<'_, BLEINTRAWSTAT_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Encryption engine interrupt raw status"]
    #[inline(always)]
    pub fn cryptintrawstat(&mut self) -> crate::BitWriter<'_, BLEINTRAWSTAT_SPEC> {
        <crate::BitWriter<'_, BLEINTRAWSTAT_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Error interrupt raw status"]
    #[inline(always)]
    pub fn errorintrawstat(&mut self) -> crate::BitWriter<'_, BLEINTRAWSTAT_SPEC> {
        <crate::BitWriter<'_, BLEINTRAWSTAT_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Gross target timer interrupt raw status"]
    #[inline(always)]
    pub fn grosstgtimintrawstat(&mut self) -> crate::BitWriter<'_, BLEINTRAWSTAT_SPEC> {
        <crate::BitWriter<'_, BLEINTRAWSTAT_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Fine target timer interrupt raw status"]
    #[inline(always)]
    pub fn finetgtimintrawstat(&mut self) -> crate::BitWriter<'_, BLEINTRAWSTAT_SPEC> {
        <crate::BitWriter<'_, BLEINTRAWSTAT_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - End of event/anticipated pre-fetch abort interrupt raw status"]
    #[inline(always)]
    pub fn eventapfaintrawstat(&mut self) -> crate::BitWriter<'_, BLEINTRAWSTAT_SPEC> {
        <crate::BitWriter<'_, BLEINTRAWSTAT_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Software triggered interrupt raw status"]
    #[inline(always)]
    pub fn swintrawstat(&mut self) -> crate::BitWriter<'_, BLEINTRAWSTAT_SPEC> {
        <crate::BitWriter<'_, BLEINTRAWSTAT_SPEC>>::new(self, 9)
    }
}
#[doc = "`BLEINTRAWSTAT` register"]
pub struct BLEINTRAWSTAT_SPEC;
unsafe impl crate::RegisterSpec for BLEINTRAWSTAT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
