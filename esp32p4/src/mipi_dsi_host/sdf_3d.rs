#[doc = "Register `SDF_3D` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SDF_3D` writer"]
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
    #[doc = "Bits 0:1 - NA"]
    #[inline(always)]
    pub fn mode_3d(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - NA"]
    #[inline(always)]
    pub fn format_3d(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn second_vsync(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn right_first(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 16 - NA"]
    #[inline(always)]
    pub fn send_3d_cfg(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - NA"]
    #[inline(always)]
    pub fn mode_3d(&mut self) -> crate::FieldWriter<'_, SDF_3D_SPEC, 2> {
        <crate::FieldWriter<'_, SDF_3D_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - NA"]
    #[inline(always)]
    pub fn format_3d(&mut self) -> crate::FieldWriter<'_, SDF_3D_SPEC, 2> {
        <crate::FieldWriter<'_, SDF_3D_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn second_vsync(&mut self) -> crate::BitWriter<'_, SDF_3D_SPEC> {
        <crate::BitWriter<'_, SDF_3D_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn right_first(&mut self) -> crate::BitWriter<'_, SDF_3D_SPEC> {
        <crate::BitWriter<'_, SDF_3D_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 16 - NA"]
    #[inline(always)]
    pub fn send_3d_cfg(&mut self) -> crate::BitWriter<'_, SDF_3D_SPEC> {
        <crate::BitWriter<'_, SDF_3D_SPEC>>::new(self, 16)
    }
}
#[doc = "`SDF_3D` register"]
pub struct SDF_3D_SPEC;
unsafe impl crate::RegisterSpec for SDF_3D_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
