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
    #[doc = "0: Hysteresis level 0."]
    Level0 = 0,
    #[doc = "1: Hysteresis level 1."]
    Level1 = 1,
    #[doc = "2: Hysteresis level 2."]
    Level2 = 2,
    #[doc = "4: Hysteresis level 3."]
    Level3 = 4,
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
            0 => Some(HYSTERESIS::Level0),
            1 => Some(HYSTERESIS::Level1),
            2 => Some(HYSTERESIS::Level2),
            4 => Some(HYSTERESIS::Level3),
            _ => None,
        }
    }
    #[doc = "Hysteresis level 0."]
    #[inline(always)]
    pub fn is_level0(&self) -> bool {
        *self == HYSTERESIS::Level0
    }
    #[doc = "Hysteresis level 1."]
    #[inline(always)]
    pub fn is_level1(&self) -> bool {
        *self == HYSTERESIS::Level1
    }
    #[doc = "Hysteresis level 2."]
    #[inline(always)]
    pub fn is_level2(&self) -> bool {
        *self == HYSTERESIS::Level2
    }
    #[doc = "Hysteresis level 3."]
    #[inline(always)]
    pub fn is_level3(&self) -> bool {
        *self == HYSTERESIS::Level3
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, HYSTERESIS>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Hysteresis level 0."]
    #[inline(always)]
    pub fn level0(self) -> &'a mut REG::W {
        self.variant(HYSTERESIS::Level0)
    }
    #[doc = "Hysteresis level 1."]
    #[inline(always)]
    pub fn level1(self) -> &'a mut REG::W {
        self.variant(HYSTERESIS::Level1)
    }
    #[doc = "Hysteresis level 2."]
    #[inline(always)]
    pub fn level2(self) -> &'a mut REG::W {
        self.variant(HYSTERESIS::Level2)
    }
    #[doc = "Hysteresis level 3."]
    #[inline(always)]
    pub fn level3(self) -> &'a mut REG::W {
        self.variant(HYSTERESIS::Level3)
    }
}
#[doc = "internal vref cfg singal,0~2.3v step is 330mv\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PAD_COMP_DREF {
    #[doc = "0: 0% of VDD."]
    Pct0  = 0,
    #[doc = "1: 10% of VDD."]
    Pct10 = 1,
    #[doc = "2: 20% of VDD."]
    Pct20 = 2,
    #[doc = "3: 30% of VDD."]
    Pct30 = 3,
    #[doc = "4: 40% of VDD."]
    Pct40 = 4,
    #[doc = "5: 50% of VDD."]
    Pct50 = 5,
    #[doc = "6: 60% of VDD."]
    Pct60 = 6,
    #[doc = "7: 70% of VDD."]
    Pct70 = 7,
}
impl From<PAD_COMP_DREF> for u8 {
    #[inline(always)]
    fn from(variant: PAD_COMP_DREF) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for PAD_COMP_DREF {
    type Ux = u8;
}
impl crate::IsEnum for PAD_COMP_DREF {}
impl crate::FieldReader<PAD_COMP_DREF> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PAD_COMP_DREF {
        match self.bits {
            0 => PAD_COMP_DREF::Pct0,
            1 => PAD_COMP_DREF::Pct10,
            2 => PAD_COMP_DREF::Pct20,
            3 => PAD_COMP_DREF::Pct30,
            4 => PAD_COMP_DREF::Pct40,
            5 => PAD_COMP_DREF::Pct50,
            6 => PAD_COMP_DREF::Pct60,
            7 => PAD_COMP_DREF::Pct70,
            _ => unreachable!(),
        }
    }
    #[doc = "0% of VDD."]
    #[inline(always)]
    pub fn is_pct0(&self) -> bool {
        *self == PAD_COMP_DREF::Pct0
    }
    #[doc = "10% of VDD."]
    #[inline(always)]
    pub fn is_pct10(&self) -> bool {
        *self == PAD_COMP_DREF::Pct10
    }
    #[doc = "20% of VDD."]
    #[inline(always)]
    pub fn is_pct20(&self) -> bool {
        *self == PAD_COMP_DREF::Pct20
    }
    #[doc = "30% of VDD."]
    #[inline(always)]
    pub fn is_pct30(&self) -> bool {
        *self == PAD_COMP_DREF::Pct30
    }
    #[doc = "40% of VDD."]
    #[inline(always)]
    pub fn is_pct40(&self) -> bool {
        *self == PAD_COMP_DREF::Pct40
    }
    #[doc = "50% of VDD."]
    #[inline(always)]
    pub fn is_pct50(&self) -> bool {
        *self == PAD_COMP_DREF::Pct50
    }
    #[doc = "60% of VDD."]
    #[inline(always)]
    pub fn is_pct60(&self) -> bool {
        *self == PAD_COMP_DREF::Pct60
    }
    #[doc = "70% of VDD."]
    #[inline(always)]
    pub fn is_pct70(&self) -> bool {
        *self == PAD_COMP_DREF::Pct70
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, PAD_COMP_DREF, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "0% of VDD."]
    #[inline(always)]
    pub fn pct0(self) -> &'a mut REG::W {
        self.variant(PAD_COMP_DREF::Pct0)
    }
    #[doc = "10% of VDD."]
    #[inline(always)]
    pub fn pct10(self) -> &'a mut REG::W {
        self.variant(PAD_COMP_DREF::Pct10)
    }
    #[doc = "20% of VDD."]
    #[inline(always)]
    pub fn pct20(self) -> &'a mut REG::W {
        self.variant(PAD_COMP_DREF::Pct20)
    }
    #[doc = "30% of VDD."]
    #[inline(always)]
    pub fn pct30(self) -> &'a mut REG::W {
        self.variant(PAD_COMP_DREF::Pct30)
    }
    #[doc = "40% of VDD."]
    #[inline(always)]
    pub fn pct40(self) -> &'a mut REG::W {
        self.variant(PAD_COMP_DREF::Pct40)
    }
    #[doc = "50% of VDD."]
    #[inline(always)]
    pub fn pct50(self) -> &'a mut REG::W {
        self.variant(PAD_COMP_DREF::Pct50)
    }
    #[doc = "60% of VDD."]
    #[inline(always)]
    pub fn pct60(self) -> &'a mut REG::W {
        self.variant(PAD_COMP_DREF::Pct60)
    }
    #[doc = "70% of VDD."]
    #[inline(always)]
    pub fn pct70(self) -> &'a mut REG::W {
        self.variant(PAD_COMP_DREF::Pct70)
    }
}
#[doc = "pad comp mode cfg 1:external pad 0:internal vref\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PAD_COMP_MODE {
    #[doc = "0: Internal reference voltage mode."]
    Internal = 0,
    #[doc = "1: External reference voltage pad mode."]
    External = 1,
}
impl From<PAD_COMP_MODE> for bool {
    #[inline(always)]
    fn from(variant: PAD_COMP_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<PAD_COMP_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PAD_COMP_MODE {
        match self.bits {
            false => PAD_COMP_MODE::Internal,
            true => PAD_COMP_MODE::External,
        }
    }
    #[doc = "Internal reference voltage mode."]
    #[inline(always)]
    pub fn is_internal(&self) -> bool {
        *self == PAD_COMP_MODE::Internal
    }
    #[doc = "External reference voltage pad mode."]
    #[inline(always)]
    pub fn is_external(&self) -> bool {
        *self == PAD_COMP_MODE::External
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, PAD_COMP_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Internal reference voltage mode."]
    #[inline(always)]
    pub fn internal(self) -> &'a mut REG::W {
        self.variant(PAD_COMP_MODE::Internal)
    }
    #[doc = "External reference voltage pad mode."]
    #[inline(always)]
    pub fn external(self) -> &'a mut REG::W {
        self.variant(PAD_COMP_MODE::External)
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
    pub fn pad_comp_dref(&self) -> crate::FieldReader<PAD_COMP_DREF> {
        <crate::FieldReader<PAD_COMP_DREF>>::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 7 - pad comp mode cfg 1:external pad 0:internal vref"]
    #[inline(always)]
    pub fn pad_comp_mode(&self) -> crate::BitReader<PAD_COMP_MODE> {
        <crate::BitReader<PAD_COMP_MODE>>::new(((self.bits >> 7) & 1) != 0)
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
    pub fn pad_comp_dref(
        &mut self,
    ) -> crate::FieldWriter<'_, PAD_COMP_CFG_SPEC, 3, PAD_COMP_DREF, crate::Safe> {
        <crate::FieldWriter<'_, PAD_COMP_CFG_SPEC, 3, PAD_COMP_DREF, crate::Safe>>::new(self, 4)
    }
    #[doc = "Bit 7 - pad comp mode cfg 1:external pad 0:internal vref"]
    #[inline(always)]
    pub fn pad_comp_mode(&mut self) -> crate::BitWriter<'_, PAD_COMP_CFG_SPEC, PAD_COMP_MODE> {
        <crate::BitWriter<'_, PAD_COMP_CFG_SPEC, PAD_COMP_MODE>>::new(self, 7)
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
