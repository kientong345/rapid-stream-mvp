RapidStream:

1. Functional:
	- create/update/storage nickname ở frontend (session_storage)
	- room service: (yêu cầu nickname)
		+ tạo room -> nhận room-code (thành owner) -> dc cấp uid (uid có phạm vi 1 room)
		+ hủy room (owner only): room bị hủy khi owner leave hoặc owner chủ động hủy
		+ join room bằng room-code -> dc cấp uid (role viewer)
		+ leave room (any role)
	- chat service (real-time):
		+ chat -> tạo message trong phòng, mọi participant đều thấy message real-time
	- stream service: room owner hoặc admin có thể stream trên room screen
		+ mỗi thời điểm chỉ 1 user dc stream
		+ có thể pause/continue stream
	- other service:
		+ owner có thể cấp quyền admin
		+ admin có thể kick/mute/unmute user khác
		
2. non-functional:
	- mọi participant trong room luôn phải đồng bộ mọi state với nhau
	- user mới join phòng có thể ko cần thấy lịch sử chat trước đó
	- mỗi room dc tối đa n participant
	- room-code ko dc conflict

3. Estimate:
	- tỉ lệ room-req : chat/quiz-req là 1 : 1000
	- handle cùng lúc m phòng x n user per sec
	- trung bình mỗi session p message
	- ko cần persistent data
	
4. 