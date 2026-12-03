#[doc = "Register `CNNT_PAD_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CNNT_PAD_CFG` writer"]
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
    #[doc = "Bit 0 - 1: hold cnntpad when hpcpu stalls 0: not hold cnntpad when hpcpu stalls"]
    #[inline(always)]
    pub fn cnnt_pad_hold_cpu_pause_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - 1:force pull up cnntpad hold signal 0:no effect"]
    #[inline(always)]
    pub fn force_high_cnnt_pad_hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - 1:force pull low cnntpad hold signal 0:no effect"]
    #[inline(always)]
    pub fn force_low_cnnt_pad_hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - 1: hold cnntpad when hpcpu stalls 0: not hold cnntpad when hpcpu stalls"]
    #[inline(always)]
    pub fn cnnt_pad_hold_cpu_pause_en(&mut self) -> crate::BitWriter<'_, CNNT_PAD_CFG_SPEC> {
        <crate::BitWriter<'_, CNNT_PAD_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - 1:force pull up cnntpad hold signal 0:no effect"]
    #[inline(always)]
    pub fn force_high_cnnt_pad_hold(&mut self) -> crate::BitWriter<'_, CNNT_PAD_CFG_SPEC> {
        <crate::BitWriter<'_, CNNT_PAD_CFG_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - 1:force pull low cnntpad hold signal 0:no effect"]
    #[inline(always)]
    pub fn force_low_cnnt_pad_hold(&mut self) -> crate::BitWriter<'_, CNNT_PAD_CFG_SPEC> {
        <crate::BitWriter<'_, CNNT_PAD_CFG_SPEC>>::new(self, 2)
    }
}
#[doc = "`CNNT_PAD_CFG` register"]
pub struct CNNT_PAD_CFG_SPEC;
unsafe impl crate::RegisterSpec for CNNT_PAD_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
