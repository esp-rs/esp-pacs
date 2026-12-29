#[doc = "Register `PAD_COMP_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PAD_COMP_CFG` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "hys cfg singal\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum HYSTERESIS {
    #[doc = "0: 0 mV hysteresis."]
    Mv0   = 0,
    #[doc = "1: 40 mV hysteresis (0.04 V)."]
    Mv40  = 1,
    #[doc = "2: 80 mV hysteresis (0.08 V)."]
    Mv80  = 2,
    #[doc = "4: 120 mV hysteresis (0.12 V)."]
    Mv120 = 4,
}
impl From<HYSTERESIS> for u8 {
    #[inline(always)]
    fn from(variant: HYSTERESIS) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for HYSTERESIS {
    type Ux = u8;
}
impl crate::IsEnum for HYSTERESIS {}
impl crate::FieldReader<HYSTERESIS> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<HYSTERESIS> {
        match self.bits {
            0 => Some(HYSTERESIS::Mv0),
            1 => Some(HYSTERESIS::Mv40),
            2 => Some(HYSTERESIS::Mv80),
            4 => Some(HYSTERESIS::Mv120),
            _ => None,
        }
    }
    #[doc = "0 mV hysteresis."]
    #[inline(always)]
    pub fn is_mv0(&self) -> bool {
        *self == HYSTERESIS::Mv0
    }
    #[doc = "40 mV hysteresis (0.04 V)."]
    #[inline(always)]
    pub fn is_mv40(&self) -> bool {
        *self == HYSTERESIS::Mv40
    }
    #[doc = "80 mV hysteresis (0.08 V)."]
    #[inline(always)]
    pub fn is_mv80(&self) -> bool {
        *self == HYSTERESIS::Mv80
    }
    #[doc = "120 mV hysteresis (0.12 V)."]
    #[inline(always)]
    pub fn is_mv120(&self) -> bool {
        *self == HYSTERESIS::Mv120
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, HYSTERESIS>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "0 mV hysteresis."]
    #[inline(always)]
    pub fn mv0(self) -> &'a mut REG::W {
        self.variant(HYSTERESIS::Mv0)
    }
    #[doc = "40 mV hysteresis (0.04 V)."]
    #[inline(always)]
    pub fn mv40(self) -> &'a mut REG::W {
        self.variant(HYSTERESIS::Mv40)
    }
    #[doc = "80 mV hysteresis (0.08 V)."]
    #[inline(always)]
    pub fn mv80(self) -> &'a mut REG::W {
        self.variant(HYSTERESIS::Mv80)
    }
    #[doc = "120 mV hysteresis (0.12 V)."]
    #[inline(always)]
    pub fn mv120(self) -> &'a mut REG::W {
        self.variant(HYSTERESIS::Mv120)
    }
}
#[doc = "pad comp mode cfg 1:external pad 0:internal vref\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum REF_MODE {
    #[doc = "0: Internal reference voltage mode."]
    Internal = 0,
    #[doc = "1: External reference voltage mode."]
    External = 1,
}
impl From<REF_MODE> for bool {
    #[inline(always)]
    fn from(variant: REF_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<REF_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> REF_MODE {
        match self.bits {
            false => REF_MODE::Internal,
            true => REF_MODE::External,
        }
    }
    #[doc = "Internal reference voltage mode."]
    #[inline(always)]
    pub fn is_internal(&self) -> bool {
        *self == REF_MODE::Internal
    }
    #[doc = "External reference voltage mode."]
    #[inline(always)]
    pub fn is_external(&self) -> bool {
        *self == REF_MODE::External
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, REF_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Internal reference voltage mode."]
    #[inline(always)]
    pub fn internal(self) -> &'a mut REG::W {
        self.variant(REF_MODE::Internal)
    }
    #[doc = "External reference voltage mode."]
    #[inline(always)]
    pub fn external(self) -> &'a mut REG::W {
        self.variant(REF_MODE::External)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - hys cfg singal"]
    #[inline(always)]
    pub fn pad_comp_hys(&self) -> crate::FieldReader<HYSTERESIS> {
        <crate::FieldReader<HYSTERESIS>>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - enable hys function,only works while pad comp mode = 0"]
    #[inline(always)]
    pub fn pad_comp_hys_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:6 - internal vref cfg singal,0~2.3v step is 330mv"]
    #[inline(always)]
    pub fn pad_comp_dref(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7 - pad comp mode cfg 1:external pad 0:internal vref"]
    #[inline(always)]
    pub fn pad_comp_mode(&self) -> crate::BitReader<REF_MODE> {
        <crate::BitReader<REF_MODE>>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - pad comp xpd"]
    #[inline(always)]
    pub fn pad_comp_xpd(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:2 - hys cfg singal"]
    #[inline(always)]
    pub fn pad_comp_hys(&mut self) -> crate::FieldWriter<'_, PAD_COMP_CFG_SPEC, 3, HYSTERESIS> {
        <crate::FieldWriter<'_, PAD_COMP_CFG_SPEC, 3, HYSTERESIS>>::new(self, 0)
    }
    #[doc = "Bit 3 - enable hys function,only works while pad comp mode = 0"]
    #[inline(always)]
    pub fn pad_comp_hys_en(&mut self) -> crate::BitWriter<'_, PAD_COMP_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_COMP_CFG_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:6 - internal vref cfg singal,0~2.3v step is 330mv"]
    #[inline(always)]
    pub fn pad_comp_dref(&mut self) -> crate::FieldWriter<'_, PAD_COMP_CFG_SPEC, 3> {
        <crate::FieldWriter<'_, PAD_COMP_CFG_SPEC, 3>>::new(self, 4)
    }
    #[doc = "Bit 7 - pad comp mode cfg 1:external pad 0:internal vref"]
    #[inline(always)]
    pub fn pad_comp_mode(&mut self) -> crate::BitWriter<'_, PAD_COMP_CFG_SPEC, REF_MODE> {
        <crate::BitWriter<'_, PAD_COMP_CFG_SPEC, REF_MODE>>::new(self, 7)
    }
    #[doc = "Bit 8 - pad comp xpd"]
    #[inline(always)]
    pub fn pad_comp_xpd(&mut self) -> crate::BitWriter<'_, PAD_COMP_CFG_SPEC> {
        <crate::BitWriter<'_, PAD_COMP_CFG_SPEC>>::new(self, 8)
    }
}
#[doc = "`PAD_COMP_CFG` register"]
pub struct PAD_COMP_CFG_SPEC;
unsafe impl crate::RegisterSpec for PAD_COMP_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
