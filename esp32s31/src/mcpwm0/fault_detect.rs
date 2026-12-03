#[doc = "Register `FAULT_DETECT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FAULT_DETECT` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to enable event_f0 generation.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn f0_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether or not to enable event_f1 generation.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn f1_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether or not to enable event_f2 generation.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn f2_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures event_f0 trigger polarity on FAULT0 source from GPIO matrix.\\\\0: Level low\\\\1: Level high"]
    #[inline(always)]
    pub fn f0_pole(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures event_f1 trigger polarity on FAULT1 source from GPIO matrix.\\\\0: Level low\\\\1: Level high"]
    #[inline(always)]
    pub fn f1_pole(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures event_f2 trigger polarity on FAULT2 source from GPIO matrix.\\\\0: Level low\\\\1: Level high"]
    #[inline(always)]
    pub fn f2_pole(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Represents whether or not an event_f0 is on going.\\\\0: No action\\\\1: On going"]
    #[inline(always)]
    pub fn event_f0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Represents whether or not an event_f1 is on going.\\\\0: No action\\\\1: On going"]
    #[inline(always)]
    pub fn event_f1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Represents whether or not an event_f2 is on going.\\\\0: No action\\\\1: On going"]
    #[inline(always)]
    pub fn event_f2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to enable event_f0 generation.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn f0_en(&mut self) -> crate::BitWriter<'_, FAULT_DETECT_SPEC> {
        <crate::BitWriter<'_, FAULT_DETECT_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to enable event_f1 generation.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn f1_en(&mut self) -> crate::BitWriter<'_, FAULT_DETECT_SPEC> {
        <crate::BitWriter<'_, FAULT_DETECT_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to enable event_f2 generation.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn f2_en(&mut self) -> crate::BitWriter<'_, FAULT_DETECT_SPEC> {
        <crate::BitWriter<'_, FAULT_DETECT_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures event_f0 trigger polarity on FAULT0 source from GPIO matrix.\\\\0: Level low\\\\1: Level high"]
    #[inline(always)]
    pub fn f0_pole(&mut self) -> crate::BitWriter<'_, FAULT_DETECT_SPEC> {
        <crate::BitWriter<'_, FAULT_DETECT_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures event_f1 trigger polarity on FAULT1 source from GPIO matrix.\\\\0: Level low\\\\1: Level high"]
    #[inline(always)]
    pub fn f1_pole(&mut self) -> crate::BitWriter<'_, FAULT_DETECT_SPEC> {
        <crate::BitWriter<'_, FAULT_DETECT_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures event_f2 trigger polarity on FAULT2 source from GPIO matrix.\\\\0: Level low\\\\1: Level high"]
    #[inline(always)]
    pub fn f2_pole(&mut self) -> crate::BitWriter<'_, FAULT_DETECT_SPEC> {
        <crate::BitWriter<'_, FAULT_DETECT_SPEC>>::new(self, 5)
    }
}
#[doc = "`FAULT_DETECT` register"]
pub struct FAULT_DETECT_SPEC;
unsafe impl crate::RegisterSpec for FAULT_DETECT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
