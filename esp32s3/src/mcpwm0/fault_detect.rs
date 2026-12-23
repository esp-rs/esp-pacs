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
#[doc = "Configures the polarity of the fault trigger on FAULT%s source from GPIO matrix.\\0: Level low\\1: Level high\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum POLE {
    #[doc = "0: Active low fault trigger."]
    Low  = 0,
    #[doc = "1: Active high fault trigger."]
    High = 1,
}
impl From<POLE> for bool {
    #[inline(always)]
    fn from(variant: POLE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<POLE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> POLE {
        match self.bits {
            false => POLE::Low,
            true => POLE::High,
        }
    }
    #[doc = "Active low fault trigger."]
    #[inline(always)]
    pub fn is_low(&self) -> bool {
        *self == POLE::Low
    }
    #[doc = "Active high fault trigger."]
    #[inline(always)]
    pub fn is_high(&self) -> bool {
        *self == POLE::High
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, POLE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Active low fault trigger."]
    #[inline(always)]
    pub fn low(self) -> &'a mut REG::W {
        self.variant(POLE::Low)
    }
    #[doc = "Active high fault trigger."]
    #[inline(always)]
    pub fn high(self) -> &'a mut REG::W {
        self.variant(POLE::High)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "When set, event_f(0-2) generation is enabled"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `F0_EN` field.</div>"]
    #[inline(always)]
    pub fn f_en(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader>::new(((self.bits >> n) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "When set, event_f(0-2) generation is enabled"]
    #[inline(always)]
    pub fn f_en_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 0, 1, 1, 3)
    }
    #[doc = "Configures the polarity of the fault trigger on FAULT(0-2) source from GPIO matrix.\\0: Level low\\1: Level high"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `F0_POLE` field.</div>"]
    #[inline(always)]
    pub fn f_pole(&self, n: u8) -> crate::BitReader<POLE> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitReader<POLE>>::new(((self.bits >> (n + 3)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = "Configures the polarity of the fault trigger on FAULT(0-2) source from GPIO matrix.\\0: Level low\\1: Level high"]
    #[inline(always)]
    pub fn f_pole_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader<POLE>> {
        crate::FieldArrayIter::new(self.bits, 3, 1, 1, 3)
    }
    #[doc = "Bit 6 - Set and reset by hardware. If set, event_f0 is on going"]
    #[inline(always)]
    pub fn event_f0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Set and reset by hardware. If set, event_f1 is on going"]
    #[inline(always)]
    pub fn event_f1(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Set and reset by hardware. If set, event_f2 is on going"]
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
    #[doc = "When set, event_f(0-2) generation is enabled"]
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
    pub fn f_pole(&mut self, n: u8) -> crate::BitWriter<'_, FAULT_DETECT_SPEC, POLE> {
        #[allow(clippy::no_effect)]
        [(); 3][n as usize];
        <crate::BitWriter<'_, FAULT_DETECT_SPEC, POLE>>::new(self, n + 3)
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
