#[doc = "Register `WAKEUP1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `WAKEUP1` writer"]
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
    #[doc = "Bits 0:11 - Lower threshold."]
    #[inline(always)]
    pub fn sar1_wakeup_th_low(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 14:25 - Upper threshold."]
    #[inline(always)]
    pub fn sar1_wakeup_th_high(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 14) & 0x0fff) as u16)
    }
    #[doc = "Bit 29 - Indicates that this wakeup event arose from exceeding upper threshold."]
    #[inline(always)]
    pub fn sar1_wakeup_over_upper_th(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Wakeup function enable."]
    #[inline(always)]
    pub fn sar1_wakeup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - 0:absolute value comparison mode. 1: relative value comparison mode."]
    #[inline(always)]
    pub fn sar1_wakeup_mode(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:11 - Lower threshold."]
    #[inline(always)]
    pub fn sar1_wakeup_th_low(&mut self) -> crate::FieldWriter<'_, WAKEUP1_SPEC, 12, u16> {
        <crate::FieldWriter<'_, WAKEUP1_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bits 14:25 - Upper threshold."]
    #[inline(always)]
    pub fn sar1_wakeup_th_high(&mut self) -> crate::FieldWriter<'_, WAKEUP1_SPEC, 12, u16> {
        <crate::FieldWriter<'_, WAKEUP1_SPEC, 12, u16>>::new(self, 14)
    }
    #[doc = "Bit 30 - Wakeup function enable."]
    #[inline(always)]
    pub fn sar1_wakeup_en(&mut self) -> crate::BitWriter<'_, WAKEUP1_SPEC> {
        <crate::BitWriter<'_, WAKEUP1_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - 0:absolute value comparison mode. 1: relative value comparison mode."]
    #[inline(always)]
    pub fn sar1_wakeup_mode(&mut self) -> crate::BitWriter<'_, WAKEUP1_SPEC> {
        <crate::BitWriter<'_, WAKEUP1_SPEC>>::new(self, 31)
    }
}
#[doc = "`WAKEUP1` register"]
pub struct WAKEUP1_SPEC;
unsafe impl crate::RegisterSpec for WAKEUP1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03ff_c000;
}
