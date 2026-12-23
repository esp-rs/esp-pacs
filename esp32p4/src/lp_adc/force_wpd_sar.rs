#[doc = "Register `FORCE_WPD_SAR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FORCE_WPD_SAR` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "2'b11:software control, force on. 2'b10:software control, force off. 2'b0x:hardware control.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FORCE_XPD_SAR {
    #[doc = "0: Controlled by FSM."]
    Fsm      = 0,
    #[doc = "2: Force SAR ADC powered down."]
    ForceOff = 2,
    #[doc = "3: Force SAR ADC powered on."]
    ForceOn  = 3,
}
impl From<FORCE_XPD_SAR> for u8 {
    #[inline(always)]
    fn from(variant: FORCE_XPD_SAR) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for FORCE_XPD_SAR {
    type Ux = u8;
}
impl crate::IsEnum for FORCE_XPD_SAR {}
impl crate::FieldReader<FORCE_XPD_SAR> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<FORCE_XPD_SAR> {
        match self.bits {
            0 => Some(FORCE_XPD_SAR::Fsm),
            2 => Some(FORCE_XPD_SAR::ForceOff),
            3 => Some(FORCE_XPD_SAR::ForceOn),
            _ => None,
        }
    }
    #[doc = "Controlled by FSM."]
    #[inline(always)]
    pub fn is_fsm(&self) -> bool {
        *self == FORCE_XPD_SAR::Fsm
    }
    #[doc = "Force SAR ADC powered down."]
    #[inline(always)]
    pub fn is_force_off(&self) -> bool {
        *self == FORCE_XPD_SAR::ForceOff
    }
    #[doc = "Force SAR ADC powered on."]
    #[inline(always)]
    pub fn is_force_on(&self) -> bool {
        *self == FORCE_XPD_SAR::ForceOn
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, FORCE_XPD_SAR>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Controlled by FSM."]
    #[inline(always)]
    pub fn fsm(self) -> &'a mut REG::W {
        self.variant(FORCE_XPD_SAR::Fsm)
    }
    #[doc = "Force SAR ADC powered down."]
    #[inline(always)]
    pub fn force_off(self) -> &'a mut REG::W {
        self.variant(FORCE_XPD_SAR::ForceOff)
    }
    #[doc = "Force SAR ADC powered on."]
    #[inline(always)]
    pub fn force_on(self) -> &'a mut REG::W {
        self.variant(FORCE_XPD_SAR::ForceOn)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:1 - 2'b11:software control, force on. 2'b10:software control, force off. 2'b0x:hardware control."]
    #[inline(always)]
    pub fn force_xpd_sar1(&self) -> crate::FieldReader<FORCE_XPD_SAR> {
        <crate::FieldReader<FORCE_XPD_SAR>>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - 2'b11:software control, force on. 2'b10:software control, force off. 2'b0x:hardware control."]
    #[inline(always)]
    pub fn force_xpd_sar2(&self) -> crate::FieldReader<FORCE_XPD_SAR> {
        <crate::FieldReader<FORCE_XPD_SAR>>::new(((self.bits >> 2) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - 2'b11:software control, force on. 2'b10:software control, force off. 2'b0x:hardware control."]
    #[inline(always)]
    pub fn force_xpd_sar1(
        &mut self,
    ) -> crate::FieldWriter<'_, FORCE_WPD_SAR_SPEC, 2, FORCE_XPD_SAR> {
        <crate::FieldWriter<'_, FORCE_WPD_SAR_SPEC, 2, FORCE_XPD_SAR>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - 2'b11:software control, force on. 2'b10:software control, force off. 2'b0x:hardware control."]
    #[inline(always)]
    pub fn force_xpd_sar2(
        &mut self,
    ) -> crate::FieldWriter<'_, FORCE_WPD_SAR_SPEC, 2, FORCE_XPD_SAR> {
        <crate::FieldWriter<'_, FORCE_WPD_SAR_SPEC, 2, FORCE_XPD_SAR>>::new(self, 2)
    }
}
#[doc = "`FORCE_WPD_SAR` register"]
pub struct FORCE_WPD_SAR_SPEC;
unsafe impl crate::RegisterSpec for FORCE_WPD_SAR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
