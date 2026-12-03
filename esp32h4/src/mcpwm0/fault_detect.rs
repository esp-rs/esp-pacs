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
    #[doc = "Configures whether or not to enable event_f(0-2) generation.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `F0_EN` field.</div>"]
    #[inline(always)]
    pub fn f_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures whether or not to enable event_f(0-2) generation.\\\\0: Disable\\\\1: Enable"]
    #[inline(always)]
    pub fn f_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 3)
    }
    #[doc = "Configures the polarity of the fault trigger on FAULT(0-2) source from GPIO matrix.\\0: Level low\\1: Level high"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `F0_POLE` field.</div>"]
    #[inline(always)]
    pub fn f_pole(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 3)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures the polarity of the fault trigger on FAULT(0-2) source from GPIO matrix.\\0: Level low\\1: Level high"]
    #[inline(always)]
    pub fn f_pole_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 3, 1, 1, 3)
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
    #[doc = "Configures whether or not to enable event_f(0-2) generation.\\\\0: Disable\\\\1: Enable"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `F0_EN` field.</div>"]
    #[inline(always)]
    pub fn f_en(&mut self, n: u8) -> crate::BitWriter<'_, FAULT_DETECT_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, FAULT_DETECT_SPEC>>::new(self, n)
    }
    #[doc = "Configures the polarity of the fault trigger on FAULT(0-2) source from GPIO matrix.\\0: Level low\\1: Level high"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `F0_POLE` field.</div>"]
    #[inline(always)]
    pub fn f_pole(&mut self, n: u8) -> crate::BitWriter<'_, FAULT_DETECT_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, FAULT_DETECT_SPEC>>::new(self, n + 3)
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
