#[doc = "Register `SAR_TOUCH_CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_TOUCH_CTRL1` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "1: when the counter is greater then the threshold the touch pad is considered as \"touched\" 0: when the counter is less than the threshold the touch pad is considered as \"touched\"\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TOUCH_OUT_SEL {
    #[doc = "0: Trigger touch interrupt when counter is below threshold."]
    BelowThreshold = 0,
    #[doc = "1: Trigger touch interrupt when counter is above threshold."]
    AboveThreshold = 1,
}
impl From<TOUCH_OUT_SEL> for bool {
    #[inline(always)]
    fn from(variant: TOUCH_OUT_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<TOUCH_OUT_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TOUCH_OUT_SEL {
        match self.bits {
            false => TOUCH_OUT_SEL::BelowThreshold,
            true => TOUCH_OUT_SEL::AboveThreshold,
        }
    }
    #[doc = "Trigger touch interrupt when counter is below threshold."]
    #[inline(always)]
    pub fn is_below_threshold(&self) -> bool {
        *self == TOUCH_OUT_SEL::BelowThreshold
    }
    #[doc = "Trigger touch interrupt when counter is above threshold."]
    #[inline(always)]
    pub fn is_above_threshold(&self) -> bool {
        *self == TOUCH_OUT_SEL::AboveThreshold
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, TOUCH_OUT_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Trigger touch interrupt when counter is below threshold."]
    #[inline(always)]
    pub fn below_threshold(self) -> &'a mut REG::W {
        self.variant(TOUCH_OUT_SEL::BelowThreshold)
    }
    #[doc = "Trigger touch interrupt when counter is above threshold."]
    #[inline(always)]
    pub fn above_threshold(self) -> &'a mut REG::W {
        self.variant(TOUCH_OUT_SEL::AboveThreshold)
    }
}
#[doc = "1: wakeup interrupt is generated if SET1 is \"touched\" 0: wakeup interrupt is generated only if SET1 & SET2 is both \"touched\"\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TOUCH_OUT_1EN {
    #[doc = "0: Generate wakeup interrupt only if both set 1 and set 2 are touched."]
    BothSets = 0,
    #[doc = "1: Generate wakeup interrupt if set 1 is touched."]
    Set1only = 1,
}
impl From<TOUCH_OUT_1EN> for bool {
    #[inline(always)]
    fn from(variant: TOUCH_OUT_1EN) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<TOUCH_OUT_1EN> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> TOUCH_OUT_1EN {
        match self.bits {
            false => TOUCH_OUT_1EN::BothSets,
            true => TOUCH_OUT_1EN::Set1only,
        }
    }
    #[doc = "Generate wakeup interrupt only if both set 1 and set 2 are touched."]
    #[inline(always)]
    pub fn is_both_sets(&self) -> bool {
        *self == TOUCH_OUT_1EN::BothSets
    }
    #[doc = "Generate wakeup interrupt if set 1 is touched."]
    #[inline(always)]
    pub fn is_set1only(&self) -> bool {
        *self == TOUCH_OUT_1EN::Set1only
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, TOUCH_OUT_1EN>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Generate wakeup interrupt only if both set 1 and set 2 are touched."]
    #[inline(always)]
    pub fn both_sets(self) -> &'a mut REG::W {
        self.variant(TOUCH_OUT_1EN::BothSets)
    }
    #[doc = "Generate wakeup interrupt if set 1 is touched."]
    #[inline(always)]
    pub fn set1only(self) -> &'a mut REG::W {
        self.variant(TOUCH_OUT_1EN::Set1only)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:15 - the meas length (in 8MHz)"]
    #[inline(always)]
    pub fn touch_meas_delay(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:23 - the waiting cycles (in 8MHz) between TOUCH_START and TOUCH_XPD"]
    #[inline(always)]
    pub fn touch_xpd_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 24 - 1: when the counter is greater then the threshold the touch pad is considered as \"touched\" 0: when the counter is less than the threshold the touch pad is considered as \"touched\""]
    #[inline(always)]
    pub fn touch_out_sel(&self) -> crate::BitReader<TOUCH_OUT_SEL> {
        <crate::BitReader<TOUCH_OUT_SEL>>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - 1: wakeup interrupt is generated if SET1 is \"touched\" 0: wakeup interrupt is generated only if SET1 & SET2 is both \"touched\""]
    #[inline(always)]
    pub fn touch_out_1en(&self) -> crate::BitReader<TOUCH_OUT_1EN> {
        <crate::BitReader<TOUCH_OUT_1EN>>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - 1: XPD HALL is controlled by SW. 0: XPD HALL is controlled by FSM in ULP-coprocessor"]
    #[inline(always)]
    pub fn xpd_hall_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - 1: HALL PHASE is controlled by SW 0: HALL PHASE is controlled by FSM in ULP-coprocessor"]
    #[inline(always)]
    pub fn hall_phase_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - the meas length (in 8MHz)"]
    #[inline(always)]
    pub fn touch_meas_delay(&mut self) -> crate::FieldWriter<'_, SAR_TOUCH_CTRL1_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SAR_TOUCH_CTRL1_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:23 - the waiting cycles (in 8MHz) between TOUCH_START and TOUCH_XPD"]
    #[inline(always)]
    pub fn touch_xpd_wait(&mut self) -> crate::FieldWriter<'_, SAR_TOUCH_CTRL1_SPEC, 8> {
        <crate::FieldWriter<'_, SAR_TOUCH_CTRL1_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bit 24 - 1: when the counter is greater then the threshold the touch pad is considered as \"touched\" 0: when the counter is less than the threshold the touch pad is considered as \"touched\""]
    #[inline(always)]
    pub fn touch_out_sel(&mut self) -> crate::BitWriter<'_, SAR_TOUCH_CTRL1_SPEC, TOUCH_OUT_SEL> {
        <crate::BitWriter<'_, SAR_TOUCH_CTRL1_SPEC, TOUCH_OUT_SEL>>::new(self, 24)
    }
    #[doc = "Bit 25 - 1: wakeup interrupt is generated if SET1 is \"touched\" 0: wakeup interrupt is generated only if SET1 & SET2 is both \"touched\""]
    #[inline(always)]
    pub fn touch_out_1en(&mut self) -> crate::BitWriter<'_, SAR_TOUCH_CTRL1_SPEC, TOUCH_OUT_1EN> {
        <crate::BitWriter<'_, SAR_TOUCH_CTRL1_SPEC, TOUCH_OUT_1EN>>::new(self, 25)
    }
    #[doc = "Bit 26 - 1: XPD HALL is controlled by SW. 0: XPD HALL is controlled by FSM in ULP-coprocessor"]
    #[inline(always)]
    pub fn xpd_hall_force(&mut self) -> crate::BitWriter<'_, SAR_TOUCH_CTRL1_SPEC> {
        <crate::BitWriter<'_, SAR_TOUCH_CTRL1_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - 1: HALL PHASE is controlled by SW 0: HALL PHASE is controlled by FSM in ULP-coprocessor"]
    #[inline(always)]
    pub fn hall_phase_force(&mut self) -> crate::BitWriter<'_, SAR_TOUCH_CTRL1_SPEC> {
        <crate::BitWriter<'_, SAR_TOUCH_CTRL1_SPEC>>::new(self, 27)
    }
}
#[doc = "`SAR_TOUCH_CTRL1` register"]
pub struct SAR_TOUCH_CTRL1_SPEC;
unsafe impl crate::RegisterSpec for SAR_TOUCH_CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0204_1000;
}
