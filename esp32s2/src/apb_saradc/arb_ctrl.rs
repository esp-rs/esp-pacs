#[doc = "Register `ARB_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ARB_CTRL` writer"]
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
    #[doc = "Bit 2 - ADC2 arbiter forces to enable DIG ADC2 CTRL."]
    #[inline(always)]
    pub fn apb_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - ADC2 arbiter forces to enable RTC ADC2 CTRL."]
    #[inline(always)]
    pub fn rtc_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - ADC2 arbiter forces to enable PWDET/PKDET CTRL."]
    #[inline(always)]
    pub fn wifi_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - ADC2 arbiter force grant."]
    #[inline(always)]
    pub fn grant_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:7 - Set DIG ADC2 CTRL priority."]
    #[inline(always)]
    pub fn apb_priority(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - Set RTC ADC2 CTRL priority."]
    #[inline(always)]
    pub fn rtc_priority(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - Set PWDET/PKDET CTRL priority."]
    #[inline(always)]
    pub fn wifi_priority(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bit 12 - ADC2 arbiter uses fixed priority."]
    #[inline(always)]
    pub fn fix_priority(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 2 - ADC2 arbiter forces to enable DIG ADC2 CTRL."]
    #[inline(always)]
    pub fn apb_force(&mut self) -> crate::BitWriter<'_, ARB_CTRL_SPEC> {
        <crate::BitWriter<'_, ARB_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - ADC2 arbiter forces to enable RTC ADC2 CTRL."]
    #[inline(always)]
    pub fn rtc_force(&mut self) -> crate::BitWriter<'_, ARB_CTRL_SPEC> {
        <crate::BitWriter<'_, ARB_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - ADC2 arbiter forces to enable PWDET/PKDET CTRL."]
    #[inline(always)]
    pub fn wifi_force(&mut self) -> crate::BitWriter<'_, ARB_CTRL_SPEC> {
        <crate::BitWriter<'_, ARB_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - ADC2 arbiter force grant."]
    #[inline(always)]
    pub fn grant_force(&mut self) -> crate::BitWriter<'_, ARB_CTRL_SPEC> {
        <crate::BitWriter<'_, ARB_CTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bits 6:7 - Set DIG ADC2 CTRL priority."]
    #[inline(always)]
    pub fn apb_priority(&mut self) -> crate::FieldWriter<'_, ARB_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, ARB_CTRL_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - Set RTC ADC2 CTRL priority."]
    #[inline(always)]
    pub fn rtc_priority(&mut self) -> crate::FieldWriter<'_, ARB_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, ARB_CTRL_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - Set PWDET/PKDET CTRL priority."]
    #[inline(always)]
    pub fn wifi_priority(&mut self) -> crate::FieldWriter<'_, ARB_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, ARB_CTRL_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bit 12 - ADC2 arbiter uses fixed priority."]
    #[inline(always)]
    pub fn fix_priority(&mut self) -> crate::BitWriter<'_, ARB_CTRL_SPEC> {
        <crate::BitWriter<'_, ARB_CTRL_SPEC>>::new(self, 12)
    }
}
#[doc = "`ARB_CTRL` register"]
pub struct ARB_CTRL_SPEC;
unsafe impl crate::RegisterSpec for ARB_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0900;
}
