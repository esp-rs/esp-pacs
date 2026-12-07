#[doc = "Register `DEBUG_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DEBUG_CTRL0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - Configures the data replace location. 0: not replace, 1: srm rx input, 2: srm rx bilin interpolation, 3: srm tx output, 4: blend fg input, 5: blend bg input, 6: blend output"]
    #[inline(always)]
    pub fn dbg_replace_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Configures the data replace location. 0: not replace, 1: srm rx input, 2: srm rx bilin interpolation, 3: srm tx output, 4: blend fg input, 5: blend bg input, 6: blend output"]
    #[inline(always)]
    pub fn dbg_replace_sel(&mut self) -> crate::FieldWriter<'_, DEBUG_CTRL0_SPEC, 3> {
        <crate::FieldWriter<'_, DEBUG_CTRL0_SPEC, 3>>::new(self, 0)
    }
}
#[doc = "`DEBUG_CTRL0` register"]
pub struct DEBUG_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for DEBUG_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
