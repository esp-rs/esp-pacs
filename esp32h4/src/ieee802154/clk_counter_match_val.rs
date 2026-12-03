#[doc = "Register `CLK_COUNTER_MATCH_VAL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLK_COUNTER_MATCH_VAL` writer"]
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
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn clk_count_match_val(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn clk_count_match_val(
        &mut self,
    ) -> crate::FieldWriter<'_, CLK_COUNTER_MATCH_VAL_SPEC, 16, u16> {
        <crate::FieldWriter<'_, CLK_COUNTER_MATCH_VAL_SPEC, 16, u16>>::new(self, 0)
    }
}
#[doc = "`CLK_COUNTER_MATCH_VAL` register"]
pub struct CLK_COUNTER_MATCH_VAL_SPEC;
unsafe impl crate::RegisterSpec for CLK_COUNTER_MATCH_VAL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
