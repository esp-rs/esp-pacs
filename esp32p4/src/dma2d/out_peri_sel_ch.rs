#[doc = "Register `OUT_PERI_SEL_CH%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_PERI_SEL_CH%s` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "This register is used to select peripheral for Tx channel 0: jpeg 1: display-1 2: display-2 3: display-3 7: no choose\n\nValue on reset: 7"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum OUT_PERI_SEL {
    #[doc = "0: JPEG codec."]
    Jpeg       = 0,
    #[doc = "1: PPA SRM engine."]
    PpaSrm     = 1,
    #[doc = "2: PPA blending engine background layer."]
    PpaBlendBg = 2,
    #[doc = "3: PPA blending engine foreground layer."]
    PpaBlendFg = 3,
    #[doc = "4: Dummy peripheral 4 (free for M2M)."]
    Dummy4     = 4,
    #[doc = "5: Dummy peripheral 5 (free for M2M)."]
    Dummy5     = 5,
    #[doc = "6: Dummy peripheral 6 (free for M2M)."]
    Dummy6     = 6,
    #[doc = "7: No peripheral selected."]
    None       = 7,
}
impl From<OUT_PERI_SEL> for u8 {
    #[inline(always)]
    fn from(variant: OUT_PERI_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for OUT_PERI_SEL {
    type Ux = u8;
}
impl crate::IsEnum for OUT_PERI_SEL {}
impl crate::FieldReader<OUT_PERI_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> OUT_PERI_SEL {
        match self.bits {
            0 => OUT_PERI_SEL::Jpeg,
            1 => OUT_PERI_SEL::PpaSrm,
            2 => OUT_PERI_SEL::PpaBlendBg,
            3 => OUT_PERI_SEL::PpaBlendFg,
            4 => OUT_PERI_SEL::Dummy4,
            5 => OUT_PERI_SEL::Dummy5,
            6 => OUT_PERI_SEL::Dummy6,
            7 => OUT_PERI_SEL::None,
            _ => unreachable!(),
        }
    }
    #[doc = "JPEG codec."]
    #[inline(always)]
    pub fn is_jpeg(&self) -> bool {
        *self == OUT_PERI_SEL::Jpeg
    }
    #[doc = "PPA SRM engine."]
    #[inline(always)]
    pub fn is_ppa_srm(&self) -> bool {
        *self == OUT_PERI_SEL::PpaSrm
    }
    #[doc = "PPA blending engine background layer."]
    #[inline(always)]
    pub fn is_ppa_blend_bg(&self) -> bool {
        *self == OUT_PERI_SEL::PpaBlendBg
    }
    #[doc = "PPA blending engine foreground layer."]
    #[inline(always)]
    pub fn is_ppa_blend_fg(&self) -> bool {
        *self == OUT_PERI_SEL::PpaBlendFg
    }
    #[doc = "Dummy peripheral 4 (free for M2M)."]
    #[inline(always)]
    pub fn is_dummy4(&self) -> bool {
        *self == OUT_PERI_SEL::Dummy4
    }
    #[doc = "Dummy peripheral 5 (free for M2M)."]
    #[inline(always)]
    pub fn is_dummy5(&self) -> bool {
        *self == OUT_PERI_SEL::Dummy5
    }
    #[doc = "Dummy peripheral 6 (free for M2M)."]
    #[inline(always)]
    pub fn is_dummy6(&self) -> bool {
        *self == OUT_PERI_SEL::Dummy6
    }
    #[doc = "No peripheral selected."]
    #[inline(always)]
    pub fn is_none(&self) -> bool {
        *self == OUT_PERI_SEL::None
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, OUT_PERI_SEL, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "JPEG codec."]
    #[inline(always)]
    pub fn jpeg(self) -> &'a mut REG::W {
        self.variant(OUT_PERI_SEL::Jpeg)
    }
    #[doc = "PPA SRM engine."]
    #[inline(always)]
    pub fn ppa_srm(self) -> &'a mut REG::W {
        self.variant(OUT_PERI_SEL::PpaSrm)
    }
    #[doc = "PPA blending engine background layer."]
    #[inline(always)]
    pub fn ppa_blend_bg(self) -> &'a mut REG::W {
        self.variant(OUT_PERI_SEL::PpaBlendBg)
    }
    #[doc = "PPA blending engine foreground layer."]
    #[inline(always)]
    pub fn ppa_blend_fg(self) -> &'a mut REG::W {
        self.variant(OUT_PERI_SEL::PpaBlendFg)
    }
    #[doc = "Dummy peripheral 4 (free for M2M)."]
    #[inline(always)]
    pub fn dummy4(self) -> &'a mut REG::W {
        self.variant(OUT_PERI_SEL::Dummy4)
    }
    #[doc = "Dummy peripheral 5 (free for M2M)."]
    #[inline(always)]
    pub fn dummy5(self) -> &'a mut REG::W {
        self.variant(OUT_PERI_SEL::Dummy5)
    }
    #[doc = "Dummy peripheral 6 (free for M2M)."]
    #[inline(always)]
    pub fn dummy6(self) -> &'a mut REG::W {
        self.variant(OUT_PERI_SEL::Dummy6)
    }
    #[doc = "No peripheral selected."]
    #[inline(always)]
    pub fn none(self) -> &'a mut REG::W {
        self.variant(OUT_PERI_SEL::None)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - This register is used to select peripheral for Tx channel 0: jpeg 1: display-1 2: display-2 3: display-3 7: no choose"]
    #[inline(always)]
    pub fn out_peri_sel_ch(&self) -> crate::FieldReader<OUT_PERI_SEL> {
        <crate::FieldReader<OUT_PERI_SEL>>::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - This register is used to select peripheral for Tx channel 0: jpeg 1: display-1 2: display-2 3: display-3 7: no choose"]
    #[inline(always)]
    pub fn out_peri_sel_ch(
        &mut self,
    ) -> crate::FieldWriter<'_, OUT_PERI_SEL_CH_SPEC, 3, OUT_PERI_SEL, crate::Safe> {
        <crate::FieldWriter<'_, OUT_PERI_SEL_CH_SPEC, 3, OUT_PERI_SEL, crate::Safe>>::new(self, 0)
    }
}
#[doc = "`OUT_PERI_SEL_CH%s` register"]
pub struct OUT_PERI_SEL_CH_SPEC;
unsafe impl crate::RegisterSpec for OUT_PERI_SEL_CH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x07;
}
