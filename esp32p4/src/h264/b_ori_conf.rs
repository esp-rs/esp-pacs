#[doc = "Register `B_ORI_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `B_ORI_CONF` writer"]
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
    #[doc = "Bits 0:2 - Configures video B original picture color space.\\\\0: RGB888\\\\1: RGB565\\\\2: YUV444\\\\3: YUV422\\\\4: YUV420\\\\5: GRAY\\\\Others: Invalid"]
    #[inline(always)]
    pub fn b_ori_color_space(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:2 - Configures video B original picture color space.\\\\0: RGB888\\\\1: RGB565\\\\2: YUV444\\\\3: YUV422\\\\4: YUV420\\\\5: GRAY\\\\Others: Invalid"]
    #[inline(always)]
    pub fn b_ori_color_space(&mut self) -> crate::FieldWriter<'_, B_ORI_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, B_ORI_CONF_SPEC, 3>>::new(self, 0)
    }
}
#[doc = "`B_ORI_CONF` register"]
pub struct B_ORI_CONF_SPEC;
unsafe impl crate::RegisterSpec for B_ORI_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x04;
}
