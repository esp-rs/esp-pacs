#[doc = "Register `CAM_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CAM_CONF` writer"]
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
    #[doc = "Bit 0 - this field configures data order of cam port, 0: cam_data_in, 1:{cam_data_in\\[7:0\\], cam_data_in\\[15:8\\]}"]
    #[inline(always)]
    pub fn cam_data_order(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - this field configures enable of cam 2 byte mode(input 2 bytes each clock). 0: disable, 1: enable"]
    #[inline(always)]
    pub fn cam_2byte_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:7 - this field configures idi data type for image data, 0x2a: RAW8, 0x2b: RAW10, 0x2c: RAW12"]
    #[inline(always)]
    pub fn cam_data_type(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0x3f) as u8)
    }
    #[doc = "Bit 8 - this bit configures cam data enable invert. 0: not invert, 1: invert"]
    #[inline(always)]
    pub fn cam_de_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - this bit configures cam hsync invert. 0: not invert, 1: invert"]
    #[inline(always)]
    pub fn cam_hsync_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - this bit configures cam vsync invert. 0: not invert, 1: invert"]
    #[inline(always)]
    pub fn cam_vsync_inv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:13 - this bit configures the number of clock of vsync filter length"]
    #[inline(always)]
    pub fn cam_vsync_filter_thres(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 7) as u8)
    }
    #[doc = "Bit 14 - this bit configures vsync filter en"]
    #[inline(always)]
    pub fn cam_vsync_filter_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - configures whether cam inf only has de, no hsync data. 0: has hsync, 1: no hsync"]
    #[inline(always)]
    pub fn cam_de_only(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - this field configures data order of cam port, 0: cam_data_in, 1:{cam_data_in\\[7:0\\], cam_data_in\\[15:8\\]}"]
    #[inline(always)]
    pub fn cam_data_order(&mut self) -> crate::BitWriter<'_, CAM_CONF_SPEC> {
        <crate::BitWriter<'_, CAM_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - this field configures enable of cam 2 byte mode(input 2 bytes each clock). 0: disable, 1: enable"]
    #[inline(always)]
    pub fn cam_2byte_mode(&mut self) -> crate::BitWriter<'_, CAM_CONF_SPEC> {
        <crate::BitWriter<'_, CAM_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:7 - this field configures idi data type for image data, 0x2a: RAW8, 0x2b: RAW10, 0x2c: RAW12"]
    #[inline(always)]
    pub fn cam_data_type(&mut self) -> crate::FieldWriter<'_, CAM_CONF_SPEC, 6> {
        <crate::FieldWriter<'_, CAM_CONF_SPEC, 6>>::new(self, 2)
    }
    #[doc = "Bit 8 - this bit configures cam data enable invert. 0: not invert, 1: invert"]
    #[inline(always)]
    pub fn cam_de_inv(&mut self) -> crate::BitWriter<'_, CAM_CONF_SPEC> {
        <crate::BitWriter<'_, CAM_CONF_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - this bit configures cam hsync invert. 0: not invert, 1: invert"]
    #[inline(always)]
    pub fn cam_hsync_inv(&mut self) -> crate::BitWriter<'_, CAM_CONF_SPEC> {
        <crate::BitWriter<'_, CAM_CONF_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - this bit configures cam vsync invert. 0: not invert, 1: invert"]
    #[inline(always)]
    pub fn cam_vsync_inv(&mut self) -> crate::BitWriter<'_, CAM_CONF_SPEC> {
        <crate::BitWriter<'_, CAM_CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bits 11:13 - this bit configures the number of clock of vsync filter length"]
    #[inline(always)]
    pub fn cam_vsync_filter_thres(&mut self) -> crate::FieldWriter<'_, CAM_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, CAM_CONF_SPEC, 3>>::new(self, 11)
    }
    #[doc = "Bit 14 - this bit configures vsync filter en"]
    #[inline(always)]
    pub fn cam_vsync_filter_en(&mut self) -> crate::BitWriter<'_, CAM_CONF_SPEC> {
        <crate::BitWriter<'_, CAM_CONF_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - configures whether cam inf only has de, no hsync data. 0: has hsync, 1: no hsync"]
    #[inline(always)]
    pub fn cam_de_only(&mut self) -> crate::BitWriter<'_, CAM_CONF_SPEC> {
        <crate::BitWriter<'_, CAM_CONF_SPEC>>::new(self, 15)
    }
}
#[doc = "`CAM_CONF` register"]
pub struct CAM_CONF_SPEC;
unsafe impl crate::RegisterSpec for CAM_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xa8;
}
