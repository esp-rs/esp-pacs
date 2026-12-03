#[doc = "Register `MAX_OST_AW_S%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MAX_OST_AW_S%s` writer"]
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
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn reg_max_ost_aw_s_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5"]
    #[inline(always)]
    pub fn reg_max_ost_aw_s_0(&mut self) -> crate::FieldWriter<'_, MAX_OST_AW_S_SPEC, 6> {
        <crate::FieldWriter<'_, MAX_OST_AW_S_SPEC, 6>>::new(self, 0)
    }
}
#[doc = "`MAX_OST_AW_S%s` register"]
pub struct MAX_OST_AW_S_SPEC;
unsafe impl crate::RegisterSpec for MAX_OST_AW_S_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0f;
}
