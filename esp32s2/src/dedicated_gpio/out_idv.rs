#[doc = "Register `OUT_IDV` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configure channel %s output value. 0: hold output value. 1: set output value. 2: clear output value. 3: inverse output value.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum OUT_ACTION {
    #[doc = "0: Hold output value."]
    Hold   = 0,
    #[doc = "1: Set output value to high."]
    Set    = 1,
    #[doc = "2: Clear output value to low."]
    Clear  = 2,
    #[doc = "3: Invert (toggle) output value."]
    Toggle = 3,
}
impl From<OUT_ACTION> for u8 {
    #[inline(always)]
    fn from(variant: OUT_ACTION) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for OUT_ACTION {
    type Ux = u8;
}
impl crate::IsEnum for OUT_ACTION {}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, OUT_ACTION, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Hold output value."]
    #[inline(always)]
    pub fn hold(self) -> &'a mut REG::W {
        self.variant(OUT_ACTION::Hold)
    }
    #[doc = "Set output value to high."]
    #[inline(always)]
    pub fn set_(self) -> &'a mut REG::W {
        self.variant(OUT_ACTION::Set)
    }
    #[doc = "Clear output value to low."]
    #[inline(always)]
    pub fn clear(self) -> &'a mut REG::W {
        self.variant(OUT_ACTION::Clear)
    }
    #[doc = "Invert (toggle) output value."]
    #[inline(always)]
    pub fn toggle(self) -> &'a mut REG::W {
        self.variant(OUT_ACTION::Toggle)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Configure channel (0-7) output value. 0: hold output value. 1: set output value. 2: clear output value. 3: inverse output value."]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `CH0` field.</div>"]
    #[inline(always)]
    pub fn ch(
        &mut self,
        n: u8,
    ) -> crate::FieldWriter<'_, OUT_IDV_SPEC, 2, OUT_ACTION, crate::Safe> {
        #[allow(clippy::no_effect)]
        [(); 8][n as usize];
        <crate::FieldWriter<'_, OUT_IDV_SPEC, 2, OUT_ACTION, crate::Safe>>::new(self, n * 2)
    }
}
#[doc = "`OUT_IDV` register"]
pub struct OUT_IDV_SPEC;
unsafe impl crate::RegisterSpec for OUT_IDV_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
