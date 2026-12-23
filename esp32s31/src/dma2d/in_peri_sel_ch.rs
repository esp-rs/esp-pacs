#[doc = "Register `IN_PERI_SEL_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IN_PERI_SEL_CH%s` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "This register is used to select peripheral for Rx channel 0: jpeg 1: display-1 2: display-2 7: no choose\n\nValue on reset: 7"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum IN_PERI_SEL {
    #[doc = "0: JPEG codec."]
    Jpeg     = 0,
    #[doc = "1: PPA SRM engine."]
    PpaSrm   = 1,
    #[doc = "2: PPA blending engine."]
    PpaBlend = 2,
    #[doc = "7: No peripheral selected."]
    None     = 7,
}
impl From<IN_PERI_SEL> for u8 {
    #[inline(always)]
    fn from(variant: IN_PERI_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for IN_PERI_SEL {
    type Ux = u8;
}
impl crate::IsEnum for IN_PERI_SEL {}
impl crate::FieldReader<IN_PERI_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<IN_PERI_SEL> {
        match self.bits {
            0 => Some(IN_PERI_SEL::Jpeg),
            1 => Some(IN_PERI_SEL::PpaSrm),
            2 => Some(IN_PERI_SEL::PpaBlend),
            7 => Some(IN_PERI_SEL::None),
            _ => None,
        }
    }
    #[doc = "JPEG codec."]
    #[inline(always)]
    pub fn is_jpeg(&self) -> bool {
        *self == IN_PERI_SEL::Jpeg
    }
    #[doc = "PPA SRM engine."]
    #[inline(always)]
    pub fn is_ppa_srm(&self) -> bool {
        *self == IN_PERI_SEL::PpaSrm
    }
    #[doc = "PPA blending engine."]
    #[inline(always)]
    pub fn is_ppa_blend(&self) -> bool {
        *self == IN_PERI_SEL::PpaBlend
    }
    #[doc = "No peripheral selected."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == IN_PERI_SEL::None
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, IN_PERI_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "JPEG codec."]
    #[inline(always)]
    pub fn jpeg(self) -> &'a mut REG::W {
        self.variant(IN_PERI_SEL::Jpeg)
    }
    #[doc = "PPA SRM engine."]
    #[inline(always)]
    pub fn ppa_srm(self) -> &'a mut REG::W {
        self.variant(IN_PERI_SEL::PpaSrm)
    }
    #[doc = "PPA blending engine."]
    #[inline(always)]
    pub fn ppa_blend(self) -> &'a mut REG::W {
        self.variant(IN_PERI_SEL::PpaBlend)
    }
    #[doc = "No peripheral selected."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(IN_PERI_SEL::None)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - This register is used to select peripheral for Rx channel 0: jpeg 1: display-1 2: display-2 7: no choose"]
    #[inline(always)]
    pub fn in_peri_sel_ch(&self) -> crate::FieldReader<IN_PERI_SEL> {
        <crate::FieldReader<IN_PERI_SEL>>::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - This register is used to select peripheral for Rx channel 0: jpeg 1: display-1 2: display-2 7: no choose"]
    #[inline(always)]
    pub fn in_peri_sel_ch(
        &mut self,
    ) -> crate::FieldWriter<'_, IN_PERI_SEL_CH_SPEC, 3, IN_PERI_SEL> {
        <crate::FieldWriter<'_, IN_PERI_SEL_CH_SPEC, 3, IN_PERI_SEL>>::new(self, 0)
    }
}
#[doc = "`IN_PERI_SEL_CH%s` register"]
pub struct IN_PERI_SEL_CH_SPEC;
unsafe impl crate::RegisterSpec for IN_PERI_SEL_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x07;
}
