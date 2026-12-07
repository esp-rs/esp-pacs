#[doc = "Register `A_SYS_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `A_SYS_CONF` writer"]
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
    #[doc = "Bits 0:6 - Configures when to trigger video A H264_DB_TMP_READY_INT. When the (MB number of written db temp+1) is greater than this filed in first MB line, trigger H264_DB_TMP_READY_INT. Min is 3."]
    #[inline(always)]
    pub fn a_db_tmp_ready_trigger_mb_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 7:13 - Configures when to trigger video A H264_REC_READY_INT. When the MB line number of generated reconstruct pixel is greater than this filed, trigger H264_REC_READY_INT. Min is 4."]
    #[inline(always)]
    pub fn a_rec_ready_trigger_mb_lines(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x7f) as u8)
    }
    #[doc = "Bits 14:29 - Configures video A intra cost offset when I MB compared with P MB."]
    #[inline(always)]
    pub fn a_intra_cost_cmp_offset(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 14) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:6 - Configures when to trigger video A H264_DB_TMP_READY_INT. When the (MB number of written db temp+1) is greater than this filed in first MB line, trigger H264_DB_TMP_READY_INT. Min is 3."]
    #[inline(always)]
    pub fn a_db_tmp_ready_trigger_mb_num(&mut self) -> crate::FieldWriter<'_, A_SYS_CONF_SPEC, 7> {
        <crate::FieldWriter<'_, A_SYS_CONF_SPEC, 7>>::new(self, 0)
    }
    #[doc = "Bits 7:13 - Configures when to trigger video A H264_REC_READY_INT. When the MB line number of generated reconstruct pixel is greater than this filed, trigger H264_REC_READY_INT. Min is 4."]
    #[inline(always)]
    pub fn a_rec_ready_trigger_mb_lines(&mut self) -> crate::FieldWriter<'_, A_SYS_CONF_SPEC, 7> {
        <crate::FieldWriter<'_, A_SYS_CONF_SPEC, 7>>::new(self, 7)
    }
    #[doc = "Bits 14:29 - Configures video A intra cost offset when I MB compared with P MB."]
    #[inline(always)]
    pub fn a_intra_cost_cmp_offset(&mut self) -> crate::FieldWriter<'_, A_SYS_CONF_SPEC, 16, u16> {
        <crate::FieldWriter<'_, A_SYS_CONF_SPEC, 16, u16>>::new(self, 14)
    }
}
#[doc = "`A_SYS_CONF` register"]
pub struct A_SYS_CONF_SPEC;
unsafe impl crate::RegisterSpec for A_SYS_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0203;
}
