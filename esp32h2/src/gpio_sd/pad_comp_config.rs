#[doc = "Register `PAD_COMP_CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PAD_COMP_CONFIG` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "1 to enable external reference from PAD\\[0\\]. 0 to enable internal reference, meanwhile PAD\\[0\\] can be used as a regular GPIO.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MODE_COMP {
    #[doc = "0: Compare against internal reference voltage."]
    Internal = 0,
    #[doc = "1: Compare against external reference pad."]
    External = 1,
}
impl From<MODE_COMP> for bool {
    #[inline(always)]
    fn from(variant: MODE_COMP) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<MODE_COMP> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MODE_COMP {
        match self.bits {
            false => MODE_COMP::Internal,
            true => MODE_COMP::External,
        }
    }
    #[doc = "Compare against internal reference voltage."]
    #[inline(always)]
    pub fn is_internal(&self) -> bool {
        *self == MODE_COMP::Internal
    }
    #[doc = "Compare against external reference pad."]
    #[inline(always)]
    pub fn is_external(&self) -> bool {
        *self == MODE_COMP::External
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, MODE_COMP>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Compare against internal reference voltage."]
    #[inline(always)]
    pub fn internal(self) -> &'a mut REG::W {
        self.variant(MODE_COMP::Internal)
    }
    #[doc = "Compare against external reference pad."]
    #[inline(always)]
    pub fn external(self) -> &'a mut REG::W {
        self.variant(MODE_COMP::External)
    }
}
#[doc = "internal reference voltage tuning bit. 0V to 0.7*VDDPST step 0.1*VDDPST.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum DREF_COMP {
    #[doc = "0: 0.0 * VDD reference."]
    Pct0  = 0,
    #[doc = "1: 0.1 * VDD reference."]
    Pct10 = 1,
    #[doc = "2: 0.2 * VDD reference."]
    Pct20 = 2,
    #[doc = "3: 0.3 * VDD reference."]
    Pct30 = 3,
    #[doc = "4: 0.4 * VDD reference."]
    Pct40 = 4,
    #[doc = "5: 0.5 * VDD reference."]
    Pct50 = 5,
    #[doc = "6: 0.6 * VDD reference."]
    Pct60 = 6,
    #[doc = "7: 0.7 * VDD reference."]
    Pct70 = 7,
}
impl From<DREF_COMP> for u8 {
    #[inline(always)]
    fn from(variant: DREF_COMP) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for DREF_COMP {
    type Ux = u8;
}
impl crate::IsEnum for DREF_COMP {}
impl crate::FieldReader<DREF_COMP> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> DREF_COMP {
        match self.bits {
            0 => DREF_COMP::Pct0,
            1 => DREF_COMP::Pct10,
            2 => DREF_COMP::Pct20,
            3 => DREF_COMP::Pct30,
            4 => DREF_COMP::Pct40,
            5 => DREF_COMP::Pct50,
            6 => DREF_COMP::Pct60,
            7 => DREF_COMP::Pct70,
            _ => unreachable!(),
        }
    }
    #[doc = "0.0 * VDD reference."]
    #[inline(always)]
    pub fn is_pct0(&self) -> bool {
        *self == DREF_COMP::Pct0
    }
    #[doc = "0.1 * VDD reference."]
    #[inline(always)]
    pub fn is_pct10(&self) -> bool {
        *self == DREF_COMP::Pct10
    }
    #[doc = "0.2 * VDD reference."]
    #[inline(always)]
    pub fn is_pct20(&self) -> bool {
        *self == DREF_COMP::Pct20
    }
    #[doc = "0.3 * VDD reference."]
    #[inline(always)]
    pub fn is_pct30(&self) -> bool {
        *self == DREF_COMP::Pct30
    }
    #[doc = "0.4 * VDD reference."]
    #[inline(always)]
    pub fn is_pct40(&self) -> bool {
        *self == DREF_COMP::Pct40
    }
    #[doc = "0.5 * VDD reference."]
    #[inline(always)]
    pub fn is_pct50(&self) -> bool {
        *self == DREF_COMP::Pct50
    }
    #[doc = "0.6 * VDD reference."]
    #[inline(always)]
    pub fn is_pct60(&self) -> bool {
        *self == DREF_COMP::Pct60
    }
    #[doc = "0.7 * VDD reference."]
    #[inline(always)]
    pub fn is_pct70(&self) -> bool {
        *self == DREF_COMP::Pct70
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, DREF_COMP, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "0.0 * VDD reference."]
    #[inline(always)]
    pub fn pct0(self) -> &'a mut REG::W {
        self.variant(DREF_COMP::Pct0)
    }
    #[doc = "0.1 * VDD reference."]
    #[inline(always)]
    pub fn pct10(self) -> &'a mut REG::W {
        self.variant(DREF_COMP::Pct10)
    }
    #[doc = "0.2 * VDD reference."]
    #[inline(always)]
    pub fn pct20(self) -> &'a mut REG::W {
        self.variant(DREF_COMP::Pct20)
    }
    #[doc = "0.3 * VDD reference."]
    #[inline(always)]
    pub fn pct30(self) -> &'a mut REG::W {
        self.variant(DREF_COMP::Pct30)
    }
    #[doc = "0.4 * VDD reference."]
    #[inline(always)]
    pub fn pct40(self) -> &'a mut REG::W {
        self.variant(DREF_COMP::Pct40)
    }
    #[doc = "0.5 * VDD reference."]
    #[inline(always)]
    pub fn pct50(self) -> &'a mut REG::W {
        self.variant(DREF_COMP::Pct50)
    }
    #[doc = "0.6 * VDD reference."]
    #[inline(always)]
    pub fn pct60(self) -> &'a mut REG::W {
        self.variant(DREF_COMP::Pct60)
    }
    #[doc = "0.7 * VDD reference."]
    #[inline(always)]
    pub fn pct70(self) -> &'a mut REG::W {
        self.variant(DREF_COMP::Pct70)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Pad compare enable bit."]
    #[inline(always)]
    pub fn xpd_comp(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - 1 to enable external reference from PAD\\[0\\]. 0 to enable internal reference, meanwhile PAD\\[0\\] can be used as a regular GPIO."]
    #[inline(always)]
    pub fn mode_comp(&self) -> crate::BitReader<MODE_COMP> {
        <crate::BitReader<MODE_COMP>>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:4 - internal reference voltage tuning bit. 0V to 0.7*VDDPST step 0.1*VDDPST."]
    #[inline(always)]
    pub fn dref_comp(&self) -> crate::FieldReader<DREF_COMP> {
        <crate::FieldReader<DREF_COMP>>::new(((self.bits >> 2) & 7) as u8)
    }
    #[doc = "Bits 5:6 - Zero Detect mode select."]
    #[inline(always)]
    pub fn zero_det_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Pad compare enable bit."]
    #[inline(always)]
    pub fn xpd_comp(&mut self) -> crate::BitWriter<'_, PAD_COMP_CONFIG_SPEC> {
        <crate::BitWriter<'_, PAD_COMP_CONFIG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - 1 to enable external reference from PAD\\[0\\]. 0 to enable internal reference, meanwhile PAD\\[0\\] can be used as a regular GPIO."]
    #[inline(always)]
    pub fn mode_comp(&mut self) -> crate::BitWriter<'_, PAD_COMP_CONFIG_SPEC, MODE_COMP> {
        <crate::BitWriter<'_, PAD_COMP_CONFIG_SPEC, MODE_COMP>>::new(self, 1)
    }
    #[doc = "Bits 2:4 - internal reference voltage tuning bit. 0V to 0.7*VDDPST step 0.1*VDDPST."]
    #[inline(always)]
    pub fn dref_comp(
        &mut self,
    ) -> crate::FieldWriter<'_, PAD_COMP_CONFIG_SPEC, 3, DREF_COMP, crate::Safe> {
        <crate::FieldWriter<'_, PAD_COMP_CONFIG_SPEC, 3, DREF_COMP, crate::Safe>>::new(self, 2)
    }
    #[doc = "Bits 5:6 - Zero Detect mode select."]
    #[inline(always)]
    pub fn zero_det_mode(&mut self) -> crate::FieldWriter<'_, PAD_COMP_CONFIG_SPEC, 2> {
        <crate::FieldWriter<'_, PAD_COMP_CONFIG_SPEC, 2>>::new(self, 5)
    }
}
#[doc = "`PAD_COMP_CONFIG` register"]
pub struct PAD_COMP_CONFIG_SPEC;
unsafe impl crate::RegisterSpec for PAD_COMP_CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
