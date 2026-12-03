#[doc = "Register `QOS_DEBUG_MST_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `QOS_DEBUG_MST_SEL` writer"]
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
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn reg_qos_debug_mst_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn reg_qos_debug_mst_sel(&mut self) -> crate::FieldWriter<'_, QOS_DEBUG_MST_SEL_SPEC, 4> {
        <crate::FieldWriter<'_, QOS_DEBUG_MST_SEL_SPEC, 4>>::new(self, 0)
    }
}
#[doc = "`QOS_DEBUG_MST_SEL` register"]
pub struct QOS_DEBUG_MST_SEL_SPEC;
unsafe impl crate::RegisterSpec for QOS_DEBUG_MST_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
