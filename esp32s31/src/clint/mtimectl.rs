#[doc = "Register `MTIMECTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MTIMECTL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the sampling mode of MTIME, to allow reading the 64-bit counter value consistently.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MTIME_SAM {
    #[doc = "0: No sampling"]
    None        = 0,
    #[doc = "1: Sample the upper half of the system counter when the lower half of MTIME is read"]
    SampleHigh  = 1,
    #[doc = "2: Sample the lower half of the system counter when the upper half of MTIME is read"]
    SampleLow   = 2,
    #[doc = "3: Sample the other half of the system counter when either half of MTIME is read"]
    SampleOther = 3,
}
impl From<MTIME_SAM> for u8 {
    #[inline(always)]
    fn from(variant: MTIME_SAM) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for MTIME_SAM {
    type Ux = u8;
}
impl crate::IsEnum for MTIME_SAM {}
impl crate::FieldReader<MTIME_SAM> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MTIME_SAM {
        match self.bits {
            0 => MTIME_SAM::None,
            1 => MTIME_SAM::SampleHigh,
            2 => MTIME_SAM::SampleLow,
            3 => MTIME_SAM::SampleOther,
            _ => unreachable!(),
        }
    }
    #[doc = "No sampling"]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == MTIME_SAM::None
    }
    #[doc = "Sample the upper half of the system counter when the lower half of MTIME is read"]
    #[inline(always)]
    pub fn is_sample_high(&self) -> bool {
        *self == MTIME_SAM::SampleHigh
    }
    #[doc = "Sample the lower half of the system counter when the upper half of MTIME is read"]
    #[inline(always)]
    pub fn is_sample_low(&self) -> bool {
        *self == MTIME_SAM::SampleLow
    }
    #[doc = "Sample the other half of the system counter when either half of MTIME is read"]
    #[inline(always)]
    pub fn is_sample_other(&self) -> bool {
        *self == MTIME_SAM::SampleOther
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, MTIME_SAM, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "No sampling"]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(MTIME_SAM::None)
    }
    #[doc = "Sample the upper half of the system counter when the lower half of MTIME is read"]
    #[inline(always)]
    pub fn sample_high(self) -> &'a mut REG::W {
        self.variant(MTIME_SAM::SampleHigh)
    }
    #[doc = "Sample the lower half of the system counter when the upper half of MTIME is read"]
    #[inline(always)]
    pub fn sample_low(self) -> &'a mut REG::W {
        self.variant(MTIME_SAM::SampleLow)
    }
    #[doc = "Sample the other half of the system counter when either half of MTIME is read"]
    #[inline(always)]
    pub fn sample_other(self) -> &'a mut REG::W {
        self.variant(MTIME_SAM::SampleOther)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Configures whether to enable the system counter. This bit is implemented in the CLINT of core 0 only."]
    #[inline(always)]
    pub fn mtime_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set by hardware when the system counter reaches its maximum value. Software can clear this bit by writing 0 to it."]
    #[inline(always)]
    pub fn mtime_ovf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3 - Configures the sampling mode of MTIME, to allow reading the 64-bit counter value consistently."]
    #[inline(always)]
    pub fn mtime_sam(&self) -> crate::FieldReader<MTIME_SAM> {
        <crate::FieldReader<MTIME_SAM>>::new(((self.bits >> 2) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether to enable the system counter. This bit is implemented in the CLINT of core 0 only."]
    #[inline(always)]
    pub fn mtime_en(&mut self) -> crate::BitWriter<'_, MTIMECTL_SPEC> {
        <crate::BitWriter<'_, MTIMECTL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set by hardware when the system counter reaches its maximum value. Software can clear this bit by writing 0 to it."]
    #[inline(always)]
    pub fn mtime_ovf(&mut self) -> crate::BitWriter<'_, MTIMECTL_SPEC> {
        <crate::BitWriter<'_, MTIMECTL_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:3 - Configures the sampling mode of MTIME, to allow reading the 64-bit counter value consistently."]
    #[inline(always)]
    pub fn mtime_sam(
        &mut self,
    ) -> crate::FieldWriter<'_, MTIMECTL_SPEC, 2, MTIME_SAM, crate::Safe> {
        <crate::FieldWriter<'_, MTIMECTL_SPEC, 2, MTIME_SAM, crate::Safe>>::new(self, 2)
    }
}
#[doc = "`MTIMECTL` register"]
pub struct MTIMECTL_SPEC;
unsafe impl crate::RegisterSpec for MTIMECTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
