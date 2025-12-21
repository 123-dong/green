import { PostData } from "../components/Post";

export const postSeed: PostData[] = [
  {
    id: "1",
    content:
      "Vũ trụ không chỉ lạ lùng hơn chúng ta tưởng tượng, mà còn lạ lùng hơn những gì chúng ta có thể tưởng tượng.tưởng tượng.tưởng tượng.tưởng tượng.tưởng tượng.tưởng tượng.tưởng tượng.tưởng tượng.tưởng tượng.tưởng tượng.tưởng tượng.tưởng tượng.tưởng tượng.",
    imgUrl: "https://picsum.photos/100/400?1",
    authorName: "Carl",
    authorAvtUrl: "https://i.pravatar.cc/100?img=1",
    timeAgo: "2h",
  },
  {
    id: "2",
    content:
      "Code tốt không phải là code thông minh, mà là code khiến người khác thấy yên tâm khi đọc.",
    imgUrl: "https://picsum.photos/800/600?2",
    authorName: "Ada",
    authorAvtUrl: "https://i.pravatar.cc/100?img=2",
    timeAgo: "5h",
  },
  {
    id: "3",
    content:
      "Masonry layout nhìn có vẻ ngẫu nhiên, nhưng thực ra là trật tự được ngụy trang khéo léo.",
    imgUrl: "https://picsum.photos/100/1200?3", // siêu dọc
    authorName: "Alan",
    authorAvtUrl: "https://i.pravatar.cc/100?img=3",
    timeAgo: "1d",
  },
  {
    id: "4",
    content: "Ảnh ngang rất rộng, test cắt chiều cao.",
    imgUrl: "", // ngang rộng
    authorName: "Grace",
    authorAvtUrl: "https://i.pravatar.cc/100?img=4",
    timeAgo: "2d",
  },
  {
    id: "5",
    content: "Ảnh gần vuông, masonry thường dễ xếp.",
    imgUrl: "https://picsum.photos/700/700?5", // vuông
    authorName: "Linus",
    authorAvtUrl: "https://i.pravatar.cc/100?img=5",
    timeAgo: "3d",
  },
  {
    id: "6",
    content: "Ảnh dọc chuẩn, giống video cover.",
    imgUrl: "https://picsum.photos/720/1280?6", // 9:16
    authorName: "Tim",
    authorAvtUrl: "https://i.pravatar.cc/100?img=6",
    timeAgo: "4d",
  },
  {
    id: "7",
    content: "Ảnh thấp, nhiều chữ để test chiều cao content.",
    imgUrl: "https://picsum.photos/900/400?7", // rất thấp
    authorName: "Ken",
    authorAvtUrl: "https://i.pravatar.cc/100?img=7",
    timeAgo: "5d",
  },
  {
    id: "8",
    content:
      "Ảnh dọc vừa, nhưng content dài để card cao vì text chứ không phải ảnh. Đây là trường hợp dễ phá layout nếu làm sai.",
    imgUrl: "https://picsum.photos/600/1000?8",
    authorName: "Edsger",
    authorAvtUrl: "https://i.pravatar.cc/100?img=8",
    timeAgo: "6d",
  },
];
