#[doc = "Register `LUT_WDATA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LUT_WDATA` writer"]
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
    #[doc = "Bits 0:31 - this field configures the write data of lut. please initial ISP_LUT_WDATA before write ISP_LUT_CMD register"]
    #[inline(always)]
    pub fn lut_wdata(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - this field configures the write data of lut. please initial ISP_LUT_WDATA before write ISP_LUT_CMD register"]
    #[inline(always)]
    pub fn lut_wdata(&mut self) -> crate::FieldWriter<'_, LUT_WDATA_SPEC, 32, u32> {
        <crate::FieldWriter<'_, LUT_WDATA_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`LUT_WDATA` register"]
pub struct LUT_WDATA_SPEC;
unsafe impl crate::RegisterSpec for LUT_WDATA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
